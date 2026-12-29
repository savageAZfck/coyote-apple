// gen_model — generate src/model.cy from src/model_params.txt.
//
// Pure Rust (std only). The generated kernel is the exact-integer
// two-layer threshold network:
//   hidden j: h_j = sum w*b - thr_j (mod 2^64), a_j = 1 - shr(h_j, 63)
//   score   = bias + sum out_j * a_j + sum residual_i * b_i
// Every statement is a reversible += / -= whose target does not appear in
// the RHS, so `rev host fn` accepts it and the compiler derives the inverse.
//
// Usage:
//   gen_model [--params FILE] [--out FILE] [--check]
// Without --out the generated source goes to src/model.cy. --check exits 1
// if the on-disk file differs from the generated source.

use std::path::PathBuf;

struct Hidden {
    thr: i64,
    out: i64,
    terms: Vec<(usize, i64)>,
}

struct Params {
    bits: usize,
    threshold: i64,
    bias: i64,
    hidden: Vec<Hidden>,
    residual: Vec<(usize, i64)>,
}

fn parse_i64(s: &str, what: &str) -> i64 {
    s.parse::<i64>()
        .unwrap_or_else(|_| fail(&format!("{what}: bad integer '{s}'")))
}

fn parse_terms(parts: &[&str]) -> Vec<(usize, i64)> {
    let mut v = Vec::new();
    for p in parts {
        let (a, b) = p
            .split_once(':')
            .unwrap_or_else(|| panic!("term '{p}' must be idx:weight"));
        let idx: usize = a
            .parse()
            .unwrap_or_else(|_| fail(&format!("bad term index '{a}'")));
        let w: i64 = parse_i64(b, "term weight");
        if w == 0 {
            continue;
        }
        v.push((idx, w));
    }
    v
}

fn load_params(path: &PathBuf) -> Params {
    let txt = std::fs::read_to_string(path)
        .unwrap_or_else(|e| fail(&format!("read {}: {e}", path.display())));
    let mut bits: Option<usize> = None;
    let mut threshold: Option<i64> = None;
    let mut bias: Option<i64> = None;
    let mut hidden_by_idx: Vec<(usize, Hidden)> = Vec::new();
    let mut residual: Vec<(usize, i64)> = Vec::new();
    for (lineno, raw) in txt.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let p: Vec<&str> = line.split_whitespace().collect();
        match p[0] {
            "bits" => {
                if p.len() != 2 {
                    fail(&format!("line {}: bad bits line", lineno + 1));
                }
                bits = Some(p[1].parse().unwrap_or_else(|_| fail("bad bits")));
            }
            "threshold" => {
                if p.len() != 2 {
                    fail(&format!("line {}: bad threshold line", lineno + 1));
                }
                threshold = Some(parse_i64(p[1], "threshold"));
            }
            "bias" => {
                if p.len() != 2 {
                    fail(&format!("line {}: bad bias line", lineno + 1));
                }
                bias = Some(parse_i64(p[1], "bias"));
            }
            "hidden" => {
                // hidden J threshold A out W terms i:w ...
                if p.len() < 8 || p[2] != "threshold" || p[4] != "out" || p[6] != "terms" {
                    fail(&format!("line {}: bad hidden line", lineno + 1));
                }
                let idx: usize = p[1].parse().unwrap_or_else(|_| fail("bad hidden idx"));
                let thr = parse_i64(p[3], "hidden threshold");
                let out = parse_i64(p[5], "hidden out");
                let terms = parse_terms(&p[7..]);
                hidden_by_idx.push((idx, Hidden { thr, out, terms }));
            }
            "residual" => {
                if p.len() > 1 {
                    residual.extend(parse_terms(&p[1..]));
                }
            }
            other => fail(&format!("line {}: unknown key '{other}'", lineno + 1)),
        }
    }
    let bits = bits.unwrap_or_else(|| fail("model params: missing bits"));
    let threshold = threshold.unwrap_or_else(|| fail("model params: missing threshold"));
    let bias = bias.unwrap_or_else(|| fail("model params: missing bias"));
    if bits == 0 || bits > 60 {
        fail("model params: bits must be in 1..60");
    }
    hidden_by_idx.sort_by_key(|(i, _)| *i);
    for (want, (got, _)) in hidden_by_idx.iter().enumerate() {
        if want != *got {
            fail("model params: hidden indices must be contiguous from 0");
        }
    }
    let hidden: Vec<Hidden> = hidden_by_idx.into_iter().map(|(_, h)| h).collect();
    for h in &hidden {
        for (i, _) in &h.terms {
            if *i >= bits {
                fail(&format!("hidden term index {i} >= bits {bits}"));
            }
        }
    }
    for (i, _) in &residual {
        if *i >= bits {
            fail(&format!("residual term index {i} >= bits {bits}"));
        }
    }
    Params { bits, threshold, bias, hidden, residual }
}

fn score_reference(p: &Params, input: u64) -> i64 {
    let mut score = p.bias;
    for h in &p.hidden {
        let mut sum = 0i64;
        for (i, w) in &h.terms {
            if (input >> i) & 1 == 1 {
                sum += w;
            }
        }
        if sum >= h.thr {
            score += h.out;
        }
    }
    for (i, w) in &p.residual {
        if (input >> i) & 1 == 1 {
            score += w;
        }
    }
    score
}

fn add_term(out: &mut String, var: &str, bit: usize, w: i64) {
    if w <= 0 {
        // The generated model uses positive weights; keep the generator strict.
        fail("weights must be positive integers");
    }
    let mut remaining = w;
    let mut shift = 0u32;
    while remaining > 0 {
        if remaining & 1 == 1 {
            if shift == 0 {
                out.push_str(&format!("    {var} += b{bit};\n"));
            } else {
                out.push_str(&format!("    {var} += shl(b{bit}, {shift});\n"));
            }
        }
        remaining >>= 1;
        shift += 1;
    }
}

fn generate(p: &Params) -> String {
    let hcount = p.hidden.len();
    let mut fields: Vec<String> = Vec::new();
    for i in 0..p.bits {
        fields.push(format!("b{i}"));
    }
    for j in 0..hcount {
        fields.push(format!("h{j}"));
    }
    for j in 0..hcount {
        fields.push(format!("a{j}"));
    }
    fields.push("s".to_string());

    let test_input: u64 = 0x123456 & ((1u64 << p.bits.min(24)) - 1);

    let mut s = String::new();
    s.push_str("// GENERATED by tools/gen_model.rs from src/model_params.txt — do not edit.\n");
    s.push_str("// @budget garbage_bits 0\n");
    s.push_str("// @budget landauer_joules 0\n");
    s.push_str("// @budget temperature_k 300\n");
    s.push_str("// @xlate model_step\n");
    s.push_str("// @enc rev model_step\n");
    s.push_str("//\n");
    s.push_str(&format!(
        "// Sealed-Inference model v2: {} private bits, {} hidden threshold units,\n",
        p.bits, hcount
    ));
    s.push_str(&format!(
        "// bias {}, public score threshold {}, exact i64 arithmetic, zero garbage.\n\n",
        p.bias, p.threshold
    ));
    s.push_str("struct Model { ");
    s.push_str(
        &fields
            .iter()
            .map(|f| format!("{f}: i64"))
            .collect::<Vec<_>>()
            .join(", "),
    );
    s.push_str(" }\n\n");
    s.push_str("rev host fn model_step(st: Model) -> Model {\n");
    for f in &fields {
        s.push_str(&format!("    var {f} = st.{f};\n"));
    }
    for (j, h) in p.hidden.iter().enumerate() {
        let hv = format!("h{j}");
        let av = format!("a{j}");
        for (bit, w) in &h.terms {
            add_term(&mut s, &hv, *bit, *w);
        }
        s.push_str(&format!("    {hv} -= {};\n", h.thr));
        s.push_str(&format!("    {av} += 1;\n"));
        s.push_str(&format!("    {av} -= shr({hv}, 63);\n"));
    }
    s.push_str(&format!("    s += {};\n", p.bias));
    for (j, h) in p.hidden.iter().enumerate() {
        let av = format!("a{j}");
        let mut remaining = h.out;
        let mut shift = 0u32;
        while remaining > 0 {
            if remaining & 1 == 1 {
                if shift == 0 {
                    s.push_str(&format!("    s += {av};\n"));
                } else {
                    s.push_str(&format!("    s += shl({av}, {shift});\n"));
                }
            }
            remaining >>= 1;
            shift += 1;
        }
        if h.out <= 0 {
            fail("hidden out weights must be positive in generated model");
        }
    }
    for (bit, w) in &p.residual {
        add_term(&mut s, "s", *bit, *w);
    }
    s.push_str("    return Model { ");
    s.push_str(
        &fields
            .iter()
            .map(|f| format!("{f}: {f}"))
            .collect::<Vec<_>>()
            .join(", "),
    );
    s.push_str(" };\n}\n\n");

    // main: run a known input vector, check score and exact roundtrip.
    s.push_str("host fn main() -> i64 {\n");
    s.push_str("    let st = Model { ");
    let mut inits: Vec<String> = Vec::new();
    for i in 0..p.bits {
        let bit = (test_input >> i) & 1;
        inits.push(format!("b{i}: {bit}"));
    }
    for f in &fields[p.bits..] {
        inits.push(format!("{f}: 0"));
    }
    s.push_str(&inits.join(", "));
    s.push_str(" };\n");
    s.push_str("    let scored = model_step(st);\n");
    s.push_str("    let back = uncall model_step(scored);\n");
    s.push_str("    var ok = 1;\n");
    let expected = score_reference(p, test_input);
    s.push_str(&format!("    if scored.s != {expected} {{ ok = 0; }}\n"));
    s.push_str("    if back.s != 0 { ok = 0; }\n");
    s.push_str("    if back.a0 != 0 { ok = 0; }\n");
    s.push_str("    if back.h0 != 0 { ok = 0; }\n");
    s.push_str("    print(\"score =\", scored.s);\n");
    s.push_str("    print(\"roundtrip =\", ok);\n");
    s.push_str("    return ok;\n");
    s.push_str("}\n");
    s
}

fn fail(msg: &str) -> ! {
    eprintln!("gen_model: FAIL: {msg}");
    std::process::exit(1);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut params_path = PathBuf::from("src/model_params.txt");
    let mut out_path: Option<PathBuf> = None;
    let mut check = false;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--params" => {
                i += 1;
                if i >= args.len() {
                    fail("--params needs a path");
                }
                params_path = PathBuf::from(&args[i]);
            }
            "--out" => {
                i += 1;
                if i >= args.len() {
                    fail("--out needs a path");
                }
                out_path = Some(PathBuf::from(&args[i]));
            }
            "--check" => check = true,
            "--help" | "-h" => {
                println!("usage: gen_model [--params FILE] [--out FILE] [--check]");
                return;
            }
            other => fail(&format!("unknown argument '{other}'")),
        }
        i += 1;
    }
    let p = load_params(&params_path);
    let src = generate(&p);
    let out = out_path.unwrap_or_else(|| PathBuf::from("src/model.cy"));
    if check {
        let existing = std::fs::read_to_string(&out).unwrap_or_else(|e| {
            fail(&format!("--check: cannot read {}: {e}", out.display()))
        });
        if existing != src {
            fail(&format!("{} is stale; run `make gen`", out.display()));
        }
        println!(
            "gen_model: OK {} bytes bits={} hidden={} threshold={} bias={}",
            src.len(),
            p.bits,
            p.hidden.len(),
            p.threshold,
            p.bias
        );
    } else {
        std::fs::write(&out, &src)
            .unwrap_or_else(|e| fail(&format!("write {}: {e}", out.display())));
        println!(
            "gen_model: wrote {} {} bytes bits={} hidden={} threshold={} bias={}",
            out.display(),
            src.len(),
            p.bits,
            p.hidden.len(),
            p.threshold,
            p.bias
        );
    }
}
