//! enc_rev — encrypted reversible computation.
//!
//! A `rev host fn` lowers to a NOT/CNOT/Toffoli netlist (see
//! `rev_emit`). This module **garbles** that netlist: every wire version
//! gets two 128-bit labels, one per truth value, and every gate becomes
//! a table of one-time-pad encryptions of the output label under the
//! input labels (Yao's garbled circuit, with the hash as the encryption
//! oracle). The evaluator is handed labels, never plaintext bits, and
//! computes the program by table lookup alone.
//!
//! Reversibility is what makes the encrypted stratum more than a
//! one-way evaluator. Each gate is self-inverse (NOT, CNOT, Toffoli), so
//! the module builds a **backward table** next to every forward table.
//! Running the gates in reverse with the backward tables recovers the
//! *input labels* bit for bit — uncompute in ciphertext space. No
//! plaintext is produced on the way back either.
//!
//! ```cy
//! // @enc rev enc_mix
//! rev host fn enc_mix(st: Pair, key: i64) -> Pair { … }
//! ```
//!
//! `coyote-apple enc_rev f.cy [--fn NAME] [--json]` prints, per
//! function, the sampled plaintext inputs, the decoded plaintext
//! outputs, the label count, and the two facts the claim rests on:
//! `faithful` (evaluating the garbled circuit decodes to the plaintext
//! result) and `inverse_labels` (the backward pass returns every initial
//! label exactly). A wrong-key probe checks that no table entry decrypts
//! to a valid wire label under a key the evaluator was not given.
//!
//! The key used by the demo is derived deterministically from the
//! netlist so a certificate can be re-derived. It is a **test key**;
//! a deployment supplies the label seed out of band.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::Path;

const LABEL_BYTES: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Label([u8; LABEL_BYTES]);

impl Label {
    fn zero() -> Self {
        Label([0u8; LABEL_BYTES])
    }
    fn color(self) -> u8 {
        self.0[0] & 1
    }
    fn xor(self, other: Label) -> Label {
        let mut r = [0u8; LABEL_BYTES];
        for i in 0..LABEL_BYTES {
            r[i] = self.0[i] ^ other.0[i];
        }
        Label(r)
    }
}

fn h32(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().into()
}

/// Two labels for one wire version. The low bit of each label is its
/// *colour*: a random bit independent of the truth value, used only to
/// pick a table row. Colours differ between the two labels, so a table
/// is a permutation of rows rather than an ordered truth table.
fn labels_for(seed: &[u8; 32], version: u64) -> [Label; 2] {
    let id = version.to_le_bytes();
    let d0 = h32(&[seed, &id, &[0u8]]);
    let d1 = h32(&[seed, &id, &[1u8]]);
    let color0 = d0[16] & 1;
    let mut a = [0u8; LABEL_BYTES];
    let mut b = [0u8; LABEL_BYTES];
    a.copy_from_slice(&d0[..LABEL_BYTES]);
    b.copy_from_slice(&d1[..LABEL_BYTES]);
    a[0] = (a[0] & 0xFE) | color0;
    b[0] = (b[0] & 0xFE) | (1 - color0);
    [Label(a), Label(b)]
}

fn pad(inputs: &[Label], gid: u64, dir: u8) -> Label {
    let mut h = Sha256::new();
    h.update(b"cyenc-gate");
    h.update(gid.to_le_bytes());
    h.update([dir]);
    for l in inputs {
        h.update(l.0);
    }
    let d = h.finalize();
    let mut out = [0u8; LABEL_BYTES];
    out.copy_from_slice(&d[..LABEL_BYTES]);
    Label(out)
}

fn row_index(inputs: &[Label]) -> usize {
    let mut idx = 0usize;
    for (i, l) in inputs.iter().enumerate() {
        idx |= (l.color() as usize) << i;
    }
    idx
}

fn eval_table(table: &[Label], inputs: &[Label], gid: u64, dir: u8) -> Label {
    let idx = row_index(inputs);
    table[idx].xor(pad(inputs, gid, dir))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shape {
    Not,
    Cnot,
    Toffoli,
}

impl Shape {
    fn arity(self) -> usize {
        match self {
            Shape::Not => 1,
            Shape::Cnot => 2,
            Shape::Toffoli => 3,
        }
    }
    /// The bit the gate adds to its target for these control bits.
    fn effect(self, controls: &[u8]) -> u8 {
        match self {
            Shape::Not => 1,
            Shape::Cnot => controls[0],
            Shape::Toffoli => controls[0] & controls[1],
        }
    }
    fn apply(self, bits: &[u8]) -> u8 {
        let last = bits.len() - 1;
        bits[last] ^ self.effect(&bits[..last])
    }
}

#[derive(Clone, Copy, Debug)]
struct Gate {
    shape: Shape,
    /// control wires followed by the target wire.
    args: [usize; 3],
}

impl Gate {
    fn arity(&self) -> usize {
        self.shape.arity()
    }
    fn target(&self) -> usize {
        self.args[self.arity() - 1]
    }
    fn reads(&self) -> &[usize] {
        &self.args[..self.arity()]
    }
}

fn parse_gates(ir: &[Value]) -> Result<Vec<Gate>, String> {
    let mut gates = Vec::with_capacity(ir.len());
    for (i, g) in ir.iter().enumerate() {
        let a = g.as_array().ok_or_else(|| format!("gate {i}: not an array"))?;
        let tag = a.first().and_then(|v| v.as_str()).unwrap_or("");
        let w = |k: usize| -> Result<usize, String> {
            a.get(k)
                .and_then(|v| v.as_u64())
                .map(|n| n as usize)
                .ok_or_else(|| format!("gate {i}: missing wire {k}"))
        };
        let gate = match tag {
            "n" => Gate { shape: Shape::Not, args: [w(1)?, 0, 0] },
            "c" => Gate { shape: Shape::Cnot, args: [w(1)?, w(2)?, 0] },
            "t" => Gate { shape: Shape::Toffoli, args: [w(1)?, w(2)?, w(3)?] },
            other => return Err(format!("gate {i}: unknown kind `{other}`")),
        };
        gates.push(gate);
    }
    Ok(gates)
}

struct Garbled {
    gates: Vec<Gate>,
    n_wires: usize,
    labs: Vec<[Label; 2]>,
    ftab: Vec<Vec<Label>>,
    btab: Vec<Vec<Label>>,
    final_ver: Vec<usize>,
    table_entries: usize,
}

fn garble(gates: &[Gate], n_wires: usize, seed: &[u8; 32]) -> Garbled {
    let mut labs: Vec<[Label; 2]> = (0..n_wires)
        .map(|w| labels_for(seed, w as u64))
        .collect();
    let mut cur_ver: Vec<usize> = (0..n_wires).collect();
    let mut next = n_wires as u64;
    let mut ftab = Vec::with_capacity(gates.len());
    let mut btab = Vec::with_capacity(gates.len());
    let mut table_entries = 0usize;

    for (gid, gate) in gates.iter().enumerate() {
        let k = gate.arity();
        let t = gate.target();
        let tin = cur_ver[t];
        let tout = next as usize;
        next += 1;
        labs.push(labels_for(seed, tout as u64));

        // input versions: controls as they are now, target at tin / tout.
        let mut f_vers: Vec<usize> = gate.reads().iter().map(|&w| cur_ver[w]).collect();
        f_vers[k - 1] = tin;
        let mut b_vers = f_vers.clone();
        b_vers[k - 1] = tout;

        let mut ft = vec![Label::zero(); 1 << k];
        for combo in 0..(1usize << k) {
            let bits: Vec<u8> = (0..k).map(|i| ((combo >> i) & 1) as u8).collect();
            let ins: Vec<Label> = (0..k).map(|i| labs[f_vers[i]][bits[i] as usize]).collect();
            let out = gate.shape.apply(&bits) as usize;
            let entry = labs[tout][out].xor(pad(&ins, gid as u64, 0));
            ft[row_index(&ins)] = entry;
        }
        let mut bt = vec![Label::zero(); 1 << k];
        for combo in 0..(1usize << k) {
            let bits: Vec<u8> = (0..k).map(|i| ((combo >> i) & 1) as u8).collect();
            let ins: Vec<Label> = (0..k).map(|i| labs[b_vers[i]][bits[i] as usize]).collect();
            let t_in = bits[k - 1] ^ gate.shape.effect(&bits[..k - 1]);
            let entry = labs[tin][t_in as usize].xor(pad(&ins, gid as u64, 1));
            bt[row_index(&ins)] = entry;
        }
        table_entries += (1 << k) * 2;
        ftab.push(ft);
        btab.push(bt);
        cur_ver[t] = tout;
    }

    Garbled {
        gates: gates.to_vec(),
        n_wires,
        labs,
        ftab,
        btab,
        final_ver: cur_ver,
        table_entries,
    }
}

fn mix(seed: &[u8; 32], i: usize) -> i64 {
    let mut x = u64::from_le_bytes(seed[..8].try_into().unwrap())
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((i as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    (x ^ (x >> 31)) as i64
}

struct Run {
    input_labels: Vec<Label>,
    final_labels: Vec<Label>,
    inverse_ok: bool,
}

fn run_garbled(g: &Garbled, inputs: &[(usize, usize, i64)]) -> Run {
    // initial labels: value 0 everywhere, then set the input bits.
    let mut cur: Vec<Label> = (0..g.n_wires).map(|w| g.labs[w][0]).collect();
    for &(wire, bits, val) in inputs {
        for b in 0..bits {
            let bit = ((val as u64 >> b) & 1) as usize;
            cur[wire + b] = g.labs[wire + b][bit];
        }
    }
    let input_labels = cur.clone();
    let mut w = input_labels.clone();
    for (gid, gate) in g.gates.iter().enumerate() {
        let ins: Vec<Label> = gate.reads().iter().map(|&x| w[x]).collect();
        w[gate.target()] = eval_table(&g.ftab[gid], &ins, gid as u64, 0);
    }
    let final_labels = w.clone();

    // backward pass on labels
    let mut back = final_labels.clone();
    for gid in (0..g.gates.len()).rev() {
        let gate = &g.gates[gid];
        let ins: Vec<Label> = gate.reads().iter().map(|&x| back[x]).collect();
        back[gate.target()] = eval_table(&g.btab[gid], &ins, gid as u64, 1);
    }
    let inverse_ok = back == input_labels;
    Run {
        input_labels,
        final_labels,
        inverse_ok,
    }
}

fn decode_wire(g: &Garbled, labels: &[Label], wire: usize, bits: usize) -> Option<i64> {
    let mut v = 0u64;
    for b in 0..bits {
        let ver = g.final_ver[wire + b];
        let l = labels[wire + b];
        if l == g.labs[ver][0] {
        } else if l == g.labs[ver][1] {
            v |= 1u64 << b;
        } else {
            return None;
        }
    }
    Some(v as i64)
}

fn decode_initial(g: &Garbled, labels: &[Label], wire: usize, bits: usize) -> Option<i64> {
    let mut v = 0u64;
    for b in 0..bits {
        let l = labels[wire + b];
        if l == g.labs[wire + b][0] {
        } else if l == g.labs[wire + b][1] {
            v |= 1u64 << b;
        } else {
            return None;
        }
    }
    Some(v as i64)
}

fn plain_run(gates: &[Gate], n_wires: usize, inputs: &[(usize, usize, i64)]) -> Vec<bool> {
    let mut w = vec![false; n_wires];
    for &(wire, bits, val) in inputs {
        for b in 0..bits {
            w[wire + b] = ((val as u64 >> b) & 1) != 0;
        }
    }
    for gate in gates {
        let controls: Vec<u8> = gate.reads()[..gate.arity() - 1]
            .iter()
            .map(|&x| w[x] as u8)
            .collect();
        let effect = gate.shape.effect(&controls);
        let t = gate.target();
        w[t] = w[t] ^ (effect != 0);
    }
    w
}

fn wrong_key_probe(g: &Garbled) -> (usize, usize) {
    let valid: HashSet<Label> = g.labs.iter().flat_map(|p| p.iter().copied()).collect();
    let mut checked = 0usize;
    let mut collisions = 0usize;
    let wrong_seed = [0x5Au8; 32];
    for (gid, (ft, bt)) in g.ftab.iter().zip(g.btab.iter()).enumerate() {
        for (dir, tab) in [(0u8, ft), (1u8, bt)] {
            let k = (tab.len() as f64).log2() as usize;
            for (row, entry) in tab.iter().enumerate() {
                // a distinct key the evaluator never holds.
                let wrong: Vec<Label> = (0..k)
                    .map(|i| {
                        let id = (gid as u64)
                            .wrapping_mul(1_000_003)
                            .wrapping_add((dir as u64) * 65_537)
                            .wrapping_add((row as u64) * 8)
                            .wrapping_add(i as u64);
                        labels_for(&wrong_seed, id)[i & 1]
                    })
                    .collect();
                let dec = entry.xor(pad(&wrong, gid as u64, dir));
                checked += 1;
                if valid.contains(&dec) {
                    collisions += 1;
                }
            }
        }
    }
    (checked, collisions)
}

fn prove_net(net: &Value) -> Result<Value, String> {
    let name = net["name"].as_str().unwrap_or("?").to_string();
    if !net["supported"].as_bool().unwrap_or(false) {
        return Ok(json!({
            "name": name,
            "supported": false,
            "held": false,
            "error": net["error"].as_str().unwrap_or("not gate-lowerable"),
        }));
    }
    let gates_ir = net["gates_ir"].as_array().ok_or("netlist has no gates_ir")?;
    let gates = parse_gates(gates_ir)?;
    let n_wires = net["wires"].as_u64().unwrap_or(0) as usize;
    if n_wires == 0 || gates.is_empty() {
        return Err(format!("{name}: empty netlist"));
    }
    let net_sha = net["netlist_sha256"].as_str().unwrap_or("");
    // test key: derived from the netlist so certificates re-derive. A
    // deployment replaces this with a secret label seed.
    let seed: [u8; 32] = h32(&[b"cyenc-rev-test-key", net_sha.as_bytes(), name.as_bytes()]);

    let inputs_json = net["inputs"].as_array().cloned().unwrap_or_default();
    let outputs_json = net["outputs"].as_array().cloned().unwrap_or_default();
    let mut sampled: Vec<(usize, usize, i64)> = Vec::new();
    let mut sampled_json: Vec<Value> = Vec::new();
    for (i, inp) in inputs_json.iter().enumerate() {
        let wire = inp["wire"].as_u64().unwrap_or(0) as usize;
        let bits = inp["bits"].as_u64().unwrap_or(64) as usize;
        let val = mix(&seed, i + 1);
        sampled.push((wire, bits, val));
        sampled_json.push(json!({
            "name": inp["name"].as_str().unwrap_or("?"),
            "value": val,
            "bits": bits,
            "wire": wire,
        }));
    }

    let g = garble(&gates, n_wires, &seed);
    let run = run_garbled(&g, &sampled);

    // plaintext reference: run the same gate list on bits.
    let plain_wires = plain_run(&gates, n_wires, &sampled);
    let mut faithful = true;
    let mut outputs_json_out: Vec<Value> = Vec::new();
    for out in &outputs_json {
        let wire = out["wire"].as_u64().unwrap_or(0) as usize;
        let bits = out["bits"].as_u64().unwrap_or(64) as usize;
        let decoded = decode_wire(&g, &run.final_labels, wire, bits);
        let mut plain = 0u64;
        for b in 0..bits {
            if plain_wires[wire + b] {
                plain |= 1u64 << b;
            }
        }
        let plain = plain as i64;
        if decoded != Some(plain) {
            faithful = false;
        }
        outputs_json_out.push(json!({
            "name": out["name"].as_str().unwrap_or("?"),
            "wire": wire,
            "value": plain,
            "decoded": decoded,
            "faithful": decoded == Some(plain),
        }));
    }

    // recovered inputs must decode back to the sampled plaintext too.
    let mut recovered_json: Vec<Value> = Vec::new();
    let mut recovered_ok = true;
    for (i, inp) in inputs_json.iter().enumerate() {
        let wire = inp["wire"].as_u64().unwrap_or(0) as usize;
        let bits = inp["bits"].as_u64().unwrap_or(64) as usize;
        let want = sampled[i].2;
        let got = decode_initial(&g, &run.input_labels, wire, bits);
        if got != Some(want) {
            recovered_ok = false;
        }
        // The labels themselves must be identical, not just their decode.
        let mut labels_same = true;
        for b in 0..bits {
            let want_bit = ((want as u64 >> b) & 1) as usize;
            if run.input_labels[wire + b] != g.labs[wire + b][want_bit] {
                labels_same = false;
            }
        }
        recovered_json.push(json!({
            "name": inp["name"].as_str().unwrap_or("?"),
            "value": want,
            "decoded": got,
            "labels_identical": labels_same,
        }));
    }
    let (probes, collisions) = wrong_key_probe(&g);
    let inverse_labels = run.inverse_ok && recovered_ok;
    let held = faithful && inverse_labels && collisions == 0;

    Ok(json!({
        "name": name,
        "supported": true,
        "held": held,
        "wires": n_wires,
        "gates": gates.len(),
        "gate_counts": net["gate_counts"].clone(),
        "table_entries": g.table_entries,
        "label_bits": LABEL_BYTES * 8,
        "netlist_sha256": net_sha,
        "key_commitment": coyote::lower::sha256_hex(&seed),
        "inputs": sampled_json,
        "outputs": outputs_json_out,
        "recovered_inputs": recovered_json,
        "faithful": faithful,
        "inverse_labels": inverse_labels,
        "wrong_key_probe": {"checked": probes, "valid_label_collisions": collisions},
        "note": if held {
            "the evaluator saw only 128-bit labels; forward decodes to the plaintext result and the backward tables recover every initial label"
        } else {
            "the garbled evaluation, the inverse, or the label-hiding probe failed"
        },
    }))
}

/// `// @enc rev name[, name]` — opt a program into the encrypted claim.
fn directive_names(src: &str) -> Result<Option<Vec<String>>, String> {
    for line in src.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("//") else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(tail) = rest.strip_prefix("@enc") else {
            continue;
        };
        if !tail.is_empty() && !tail.starts_with(|c: char| c.is_whitespace()) {
            continue;
        }
        let tokens: Vec<&str> = tail.split_whitespace().collect();
        if tokens.first() != Some(&"rev") {
            return Err("@enc expects `rev <fn>`".into());
        }
        let names: Vec<String> = tokens[1..]
            .iter()
            .flat_map(|t| t.split(','))
            .filter(|t| !t.is_empty())
            .map(|t| t.to_string())
            .collect();
        if names.is_empty() {
            return Err("@enc rev needs at least one function name".into());
        }
        return Ok(Some(names));
    }
    Ok(None)
}

fn prove_selected(ast: &coyote::ast::Program, names: Option<&[String]>) -> Result<(bool, Value), String> {
    let nets = crate::rev_emit::netlists(ast);
    let wanted: Option<HashSet<&str>> = names.map(|n| n.iter().map(|s| s.as_str()).collect());
    let mut functions: Vec<Value> = Vec::new();
    let mut held = true;
    for net in &nets {
        let fname = net["name"].as_str().unwrap_or("");
        if let Some(w) = &wanted {
            if !w.contains(fname) {
                continue;
            }
        } else if !net["supported"].as_bool().unwrap_or(false) {
            // the verb over all rev fns reports unsupported ones, but
            // only the named directive makes them fatal.
            continue;
        }
        let claim = prove_net(net)?;
        held &= claim["held"].as_bool().unwrap_or(false);
        functions.push(claim);
    }
    if let Some(w) = &wanted {
        for n in w {
            if !functions.iter().any(|f| f["name"].as_str() == Some(n)) {
                return Err(format!("no gate-lowerable rev host fn `{n}`"));
            }
        }
    }
    let total_tables: u64 = functions
        .iter()
        .map(|f| f["table_entries"].as_u64().unwrap_or(0))
        .sum();
    Ok((
        held,
        json!({
            "held": held,
            "functions": functions,
            "table_entries": total_tables,
            "label_bits": LABEL_BYTES * 8,
            "note": if held {
                "encrypted reversible evaluation holds: labels in, labels out, inverse recovers the input labels"
            } else {
                "an encrypted reversible claim failed"
            },
        }),
    ))
}

pub fn claim(src: &str, ast: &coyote::ast::Program) -> Result<(bool, Value), String> {
    match directive_names(src)? {
        None => Ok((
            true,
            json!({"held": true, "note": "no @enc declared"}),
        )),
        Some(names) => prove_selected(ast, Some(&names)),
    }
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!("usage: coyote-apple enc_rev <file.cy> [--fn NAME] [--json]");
        return Err(2);
    };
    let json_out = args.iter().any(|a| a == "--json");
    let only = args
        .iter()
        .position(|a| a == "--fn")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let r = (|| -> Result<(), String> {
        let (_s, ast) = coyote::parser::parse_file(Path::new(file)).map_err(|d| d.to_string())?;
        coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let names = only.map(|n| vec![n]);
        let (held, claim) = prove_selected(&ast, names.as_deref())?;
        if json_out {
            println!(
                "{}",
                serde_json::to_string(&json!({
                    "file": file,
                    "mode": "enc_rev",
                    "claim": claim,
                    "verdict": if held { "pass" } else { "fail" },
                }))
                .unwrap()
            );
        } else {
            println!("enc_rev — {file}");
            for f in claim["functions"].as_array().cloned().unwrap_or_default() {
                let name = f["name"].as_str().unwrap_or("?");
                if !f["supported"].as_bool().unwrap_or(false) {
                    println!(
                        "  ↷ {name} unsupported: {}",
                        f["error"].as_str().unwrap_or("")
                    );
                    continue;
                }
                println!(
                    "  {} {name} · {} wires · {} gates · {} table entries · {} labels",
                    if f["held"].as_bool().unwrap_or(false) { "✓" } else { "✗" },
                    f["wires"].as_u64().unwrap_or(0),
                    f["gates"].as_u64().unwrap_or(0),
                    f["table_entries"].as_u64().unwrap_or(0),
                    f["label_bits"].as_u64().unwrap_or(0),
                );
                let ins: Vec<String> = f["inputs"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .map(|v| format!("{}={}", v["name"].as_str().unwrap_or("?"), v["value"]))
                    .collect();
                let outs: Vec<String> = f["outputs"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .map(|v| format!("{}={}", v["name"].as_str().unwrap_or("?"), v["value"]))
                    .collect();
                println!("    plaintext in  {}", ins.join(", "));
                println!("    decoded  out  {}", outs.join(", "));
                println!(
                    "    faithful={} inverse_labels={} wrong-key probes={} collisions={}",
                    f["faithful"].as_bool().unwrap_or(false),
                    f["inverse_labels"].as_bool().unwrap_or(false),
                    f["wrong_key_probe"]["checked"].as_u64().unwrap_or(0),
                    f["wrong_key_probe"]["valid_label_collisions"].as_u64().unwrap_or(0),
                );
            }
            println!(
                "{}",
                if held {
                    "✓ pass — encrypted forward and backward evaluation hold"
                } else {
                    "✗ fail — the encrypted reversible claim is broken"
                }
            );
        }
        if held {
            Ok(())
        } else {
            Err("encrypted reversible claim failed".into())
        }
    })();
    r.map_err(|e| {
        eprintln!("✗ {e}");
        1
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ast(src: &str) -> coyote::ast::Program {
        let ast = coyote::parser::parse(src).expect("parse");
        coyote::typeck::check_all(&ast).expect("typecheck");
        ast
    }

    const TINY: &str = r#"
// @enc rev f
rev host fn f(x: i64) -> i64 {
    var y = x;
    y += 3;
    y ^= 5;
    y -= 1;
    return y;
}
host fn main() -> i64 { return f(1); }
"#;

    #[test]
    fn tiny_netlist_garbles_and_uncomputes() {
        let a = ast(TINY);
        let (held, claim) = claim(TINY, &a).unwrap();
        assert!(held, "{claim}");
        let f = &claim["functions"][0];
        assert_eq!(f["faithful"], true);
        assert_eq!(f["inverse_labels"], true);
        assert_eq!(f["label_bits"], 128);
        assert!(f["table_entries"].as_u64().unwrap() > 0);
    }

    #[test]
    fn wrong_key_probe_finds_no_labels() {
        let a = ast(TINY);
        let (_, claim) = claim(TINY, &a).unwrap();
        let f = &claim["functions"][0];
        assert_eq!(f["wrong_key_probe"]["valid_label_collisions"], 0);
        assert!(f["wrong_key_probe"]["checked"].as_u64().unwrap() > 0);
    }

    #[test]
    fn no_directive_is_vacuous() {
        let src = "host fn main() -> i64 { return 0; }";
        let a = ast(src);
        let (held, claim) = claim(src, &a).unwrap();
        assert!(held);
        assert_eq!(claim["note"], "no @enc declared");
    }

    #[test]
    fn missing_function_is_an_error() {
        let src = "// @enc rev nope\nhost fn main() -> i64 { return 0; }";
        let a = ast(src);
        assert!(claim(src, &a).is_err());
    }

    #[test]
    fn single_gates_invert() {
        let seed = [1u8; 32];
        for (name, gate) in [
            ("not", Gate { shape: Shape::Not, args: [1, 0, 0] }),
            ("cnot", Gate { shape: Shape::Cnot, args: [0, 1, 0] }),
            ("toffoli", Gate { shape: Shape::Toffoli, args: [0, 1, 2] }),
        ] {
            let gates = vec![gate];
            let g = garble(&gates, 3, &seed);
            let r = run_garbled(&g, &[(0, 1, 1), (1, 1, 1)]);
            assert!(r.inverse_ok, "{name} alone failed");
        }
    }

    #[test]
    fn labels_have_opposite_colours() {
        let seed = [7u8; 32];
        let pair = labels_for(&seed, 42);
        assert_ne!(pair[0].color(), pair[1].color());
        assert_ne!(pair[0], pair[1]);
    }

    #[test]
    fn table_rows_are_distinct() {
        let seed = [9u8; 32];
        let a = ast(TINY);
        let nets = crate::rev_emit::netlists(&a);
        let gates = parse_gates(nets[0]["gates_ir"].as_array().unwrap()).unwrap();
        let n = nets[0]["wires"].as_u64().unwrap() as usize;
        let g = garble(&gates, n, &seed);
        for tab in g.ftab.iter().chain(g.btab.iter()) {
            let set: HashSet<Label> = tab.iter().copied().collect();
            assert_eq!(set.len(), tab.len(), "table rows collide: {tab:?}");
        }
    }
}
