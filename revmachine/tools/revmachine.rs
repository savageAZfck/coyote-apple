// revmachine — assembler, generator, reference interpreter, fuzzer, bench.
// Pure Rust, std only.
//
//   revmachine gen   <program.asm> <out.cy> [--json]
//   revmachine eval  <program.asm> [--json]
//   revmachine disasm <program.asm>
//   revmachine check <program.asm> [--json]
//   revmachine fuzz  [--cases N] [--seed S] [--json <path>]
//   revmachine bench [--nets DIR] [--iters N] [--json <path>] [program.asm ...]
//
// Machine: 16 general i64 registers (r0..r15) + 64 i64 memory cells
// (m0..m63). Every instruction is a bijection on the full 80-word state.
// The generated `rev host fn run_<name>(st: Machine) -> Machine` is
// reversed by the compiler (`uncall`); the reference interpreter checks the
// same round trip. r15 is the scratch register used by `data`.

use std::env;
use std::fs;
use std::process;
use std::time::Instant;

const NREG: usize = 16;
const NMEM: usize = 64;
const NFIELDS: usize = NREG + NMEM;
const MAX_OPS: usize = 20_000;
const MAX_MACRO_DEPTH: usize = 8;
const SCHEMA: &str = "revmachine.v1";

fn field_name(i: usize) -> String {
    if i < NREG {
        format!("r{}", i)
    } else {
        format!("m{}", i - NREG)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Add(usize, usize),
    Sub(usize, usize),
    Xor(usize, usize),
    AddI(usize, i64),
    XorI(usize, i64),
    Swap(usize, usize),
    LoadX(usize, usize),  // reg ^= mem[addr]
    StoreX(usize, usize), // mem[addr] ^= reg
    Tand(usize, usize, usize), // rd ^= rs & rt
    Txor(usize, usize, usize), // rd ^= rs ^ rt
    Xshl(usize, usize, u32),
    Xshr(usize, usize, u32),
    Xrotl(usize, usize, u32),
    Xrotr(usize, usize, u32),
    CSwap(usize, usize, usize), // if bit0(rc) { ra <=> rb }
}

impl Op {
    fn invert(self) -> Op {
        match self {
            Op::Add(a, b) => Op::Sub(a, b),
            Op::Sub(a, b) => Op::Add(a, b),
            Op::AddI(a, k) => Op::AddI(a, k.wrapping_neg()),
            Op::Xor(a, b) => Op::Xor(a, b),
            Op::XorI(a, k) => Op::XorI(a, k),
            Op::Swap(a, b) => Op::Swap(a, b),
            Op::LoadX(a, m) => Op::LoadX(a, m),
            Op::StoreX(a, m) => Op::StoreX(a, m),
            Op::Tand(a, b, c) => Op::Tand(a, b, c),
            Op::Txor(a, b, c) => Op::Txor(a, b, c),
            Op::Xshl(a, b, k) => Op::Xshl(a, b, k),
            Op::Xshr(a, b, k) => Op::Xshr(a, b, k),
            Op::Xrotl(a, b, k) => Op::Xrotl(a, b, k),
            Op::Xrotr(a, b, k) => Op::Xrotr(a, b, k),
            Op::CSwap(a, b, c) => Op::CSwap(a, b, c),
        }
    }

    fn apply(self, st: &mut [i64; NFIELDS]) {
        match self {
            Op::Add(a, b) => st[a] = st[a].wrapping_add(st[b]),
            Op::Sub(a, b) => st[a] = st[a].wrapping_sub(st[b]),
            Op::Xor(a, b) => st[a] ^= st[b],
            Op::AddI(a, k) => st[a] = st[a].wrapping_add(k),
            Op::XorI(a, k) => st[a] ^= k,
            Op::Swap(a, b) => st.swap(a, b),
            Op::LoadX(a, m) => st[a] ^= st[NREG + m],
            Op::StoreX(a, m) => st[NREG + m] ^= st[a],
            Op::Tand(a, b, c) => st[a] ^= st[b] & st[c],
            Op::Txor(a, b, c) => st[a] ^= st[b] ^ st[c],
            Op::Xshl(a, b, k) => {
                st[a] ^= ((st[b] as u64).wrapping_shl(k)) as i64;
            }
            Op::Xshr(a, b, k) => {
                st[a] ^= ((st[b] as u64).wrapping_shr(k)) as i64;
            }
            Op::Xrotl(a, b, k) => {
                st[a] ^= (st[b] as u64).rotate_left(k) as i64;
            }
            Op::Xrotr(a, b, k) => {
                st[a] ^= (st[b] as u64).rotate_right(k) as i64;
            }
            Op::CSwap(a, b, c) => {
                if st[c] & 1 == 1 {
                    st.swap(a, b);
                }
            }
        }
    }

    fn cy(self) -> String {
        match self {
            Op::Add(a, b) => format!("    {} += {};", field_name(a), field_name(b)),
            Op::Sub(a, b) => format!("    {} -= {};", field_name(a), field_name(b)),
            Op::Xor(a, b) => format!("    {} ^= {};", field_name(a), field_name(b)),
            Op::AddI(a, k) => format!("    {} += {};", field_name(a), k),
            Op::XorI(a, k) => format!("    {} ^= {};", field_name(a), k),
            Op::Swap(a, b) => format!("    {} <=> {};", field_name(a), field_name(b)),
            Op::LoadX(a, m) => format!("    {} ^= m{};", field_name(a), m),
            Op::StoreX(a, m) => format!("    m{} ^= {};", m, field_name(a)),
            Op::Tand(a, b, c) => format!(
                "    {} ^= bitand({}, {});",
                field_name(a),
                field_name(b),
                field_name(c)
            ),
            Op::Txor(a, b, c) => format!(
                "    {} ^= bitxor({}, {});",
                field_name(a),
                field_name(b),
                field_name(c)
            ),
            Op::Xshl(a, b, k) => format!("    {} ^= shl({}, {});", field_name(a), field_name(b), k),
            Op::Xshr(a, b, k) => format!("    {} ^= shr({}, {});", field_name(a), field_name(b), k),
            Op::Xrotl(a, b, k) => format!("    {} ^= rotl({}, {});", field_name(a), field_name(b), k),
            Op::Xrotr(a, b, k) => format!("    {} ^= ror({}, {});", field_name(a), field_name(b), k),
            Op::CSwap(a, b, c) => format!(
                "    if bitand({c}, 1) == 1 {{\n        {a} <=> {b};\n    }} else {{\n        {a} ^= 0;\n    }} fi (bitand({c}, 1) == 1);",
                a = field_name(a),
                b = field_name(b),
                c = field_name(c)
            ),
        }
    }

    fn text(self) -> String {
        match self {
            Op::Add(a, b) => format!("add {}, {}", field_name(a), field_name(b)),
            Op::Sub(a, b) => format!("sub {}, {}", field_name(a), field_name(b)),
            Op::Xor(a, b) => format!("xor {}, {}", field_name(a), field_name(b)),
            Op::AddI(a, k) => format!("addi {}, {}", field_name(a), k),
            Op::XorI(a, k) => format!("xori {}, {}", field_name(a), k),
            Op::Swap(a, b) => format!("swap {}, {}", field_name(a), field_name(b)),
            Op::LoadX(a, m) => format!("loadx {}, m{}", field_name(a), m),
            Op::StoreX(a, m) => format!("storex {}, m{}", field_name(a), m),
            Op::Tand(a, b, c) => format!("tand {}, {}, {}", field_name(a), field_name(b), field_name(c)),
            Op::Txor(a, b, c) => format!("txor {}, {}, {}", field_name(a), field_name(b), field_name(c)),
            Op::Xshl(a, b, k) => format!("xshl {}, {}, {}", field_name(a), field_name(b), k),
            Op::Xshr(a, b, k) => format!("xshr {}, {}, {}", field_name(a), field_name(b), k),
            Op::Xrotl(a, b, k) => format!("xrotl {}, {}, {}", field_name(a), field_name(b), k),
            Op::Xrotr(a, b, k) => format!("xrotr {}, {}, {}", field_name(a), field_name(b), k),
            Op::CSwap(a, b, c) => format!("cswap {}, {}, {}", field_name(a), field_name(b), field_name(c)),
        }
    }

    fn class(self) -> &'static str {
        match self {
            Op::Add(..) => "add",
            Op::Sub(..) => "sub",
            Op::Xor(..) => "xor",
            Op::AddI(..) => "addi",
            Op::XorI(..) => "xori",
            Op::Swap(..) => "swap",
            Op::LoadX(..) => "loadx",
            Op::StoreX(..) => "storex",
            Op::Tand(..) => "tand",
            Op::Txor(..) => "txor",
            Op::Xshl(..) => "xshl",
            Op::Xshr(..) => "xshr",
            Op::Xrotl(..) => "xrotl",
            Op::Xrotr(..) => "xrotr",
            Op::CSwap(..) => "cswap",
        }
    }
}

struct Program {
    name: String,
    outs: Vec<usize>,
    labels: Vec<(String, usize)>,
    ops: Vec<Op>,
    macro_count: usize,
}

#[derive(Clone)]
struct MacroDef {
    name: String,
    params: Vec<String>,
    body: Vec<(usize, String)>,
}

struct ParseState {
    name: String,
    outs: Vec<usize>,
    labels: Vec<(String, usize)>,
    stack: Vec<(usize, usize, Vec<Op>)>, // repeat count, line, body (root = (1, 0, ops))
    macro_calls: usize,
}

fn parse_reg(tok: &str) -> Result<usize, String> {
    let t = tok.trim();
    if let Some(rest) = t.strip_prefix('r') {
        if let Ok(n) = rest.parse::<usize>() {
            if n < NREG {
                return Ok(n);
            }
        }
    }
    Err(format!("bad register `{tok}`"))
}

fn parse_mem(tok: &str) -> Result<usize, String> {
    let t = tok.trim();
    if let Some(rest) = t.strip_prefix('m') {
        if let Ok(n) = rest.parse::<usize>() {
            if n < NMEM {
                return Ok(n);
            }
        }
    }
    Err(format!("bad memory cell `{tok}`"))
}

fn parse_field(tok: &str) -> Result<usize, String> {
    let t = tok.trim();
    if let Some(rest) = t.strip_prefix('r') {
        if let Ok(n) = rest.parse::<usize>() {
            if n < NREG {
                return Ok(n);
            }
        }
    }
    if let Some(rest) = t.strip_prefix('m') {
        if let Ok(n) = rest.parse::<usize>() {
            if n < NMEM {
                return Ok(NREG + n);
            }
        }
    }
    Err(format!("bad field `{tok}`"))
}

fn parse_imm(tok: &str) -> Result<i64, String> {
    let t = tok.trim();
    if t.is_empty() {
        return Err("empty immediate".into());
    }
    let neg = t.starts_with('-');
    let body = if neg { &t[1..] } else { t };
    if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        if hex.is_empty() {
            return Err(format!("bad imm `{tok}`"));
        }
        let v = u64::from_str_radix(hex, 16).map_err(|_| format!("bad imm `{tok}`"))?;
        if neg {
            Ok((v as i64).wrapping_neg())
        } else {
            Ok(v as i64)
        }
    } else {
        t.parse::<i64>().map_err(|_| format!("bad imm `{tok}`"))
    }
}

fn valid_ident(s: &str) -> bool {
    let mut ch = s.chars();
    match ch.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn clean_line(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    if let Some(rest) = t.strip_prefix('#') {
        let r = rest.trim();
        let first = r.split_whitespace().next().unwrap_or("");
        if first == "name" || first == "out" {
            return Some(r.to_string());
        }
        return None;
    }
    if let Some(i) = t.find('#') {
        let s = t[..i].trim();
        if s.is_empty() {
            return None;
        }
        return Some(s.to_string());
    }
    Some(t.to_string())
}

fn collect_macros(src: &str) -> Result<(Vec<MacroDef>, Vec<(usize, String)>), String> {
    let raw: Vec<(usize, &str)> = src.lines().enumerate().map(|(i, l)| (i + 1, l)).collect();
    let mut macros: Vec<MacroDef> = Vec::new();
    let mut main: Vec<(usize, String)> = Vec::new();
    let mut i = 0usize;
    while i < raw.len() {
        let (ln, rawline) = raw[i];
        if let Some(line) = clean_line(rawline) {
            let norm = line.replace(',', " ");
            let toks: Vec<&str> = norm.split_whitespace().collect();
            if toks.first() == Some(&"macro") {
                if toks.len() < 2 {
                    return Err(format!("line {ln}: macro needs a name"));
                }
                let name = toks[1].to_string();
                if !valid_ident(&name) {
                    return Err(format!("line {ln}: bad macro name `{name}`"));
                }
                if macros.iter().any(|m| m.name == name) {
                    return Err(format!("line {ln}: duplicate macro `{name}`"));
                }
                let params: Vec<String> = toks[2..].iter().map(|s| s.to_string()).collect();
                if params.len() > 9 {
                    return Err(format!("line {ln}: macro `{name}` supports at most 9 parameters"));
                }
                for (j, p) in params.iter().enumerate() {
                    if !valid_ident(p) {
                        return Err(format!("line {ln}: bad macro parameter `{p}`"));
                    }
                    if params[..j].iter().any(|q| q == p) {
                        return Err(format!("line {ln}: duplicate macro parameter `{p}`"));
                    }
                }
                let mut body: Vec<(usize, String)> = Vec::new();
                let mut closed = false;
                i += 1;
                while i < raw.len() {
                    let (bl, braw) = raw[i];
                    if let Some(bline) = clean_line(braw) {
                        let bnorm = bline.replace(',', " ");
                        let btoks: Vec<&str> = bnorm.split_whitespace().collect();
                        if btoks.first() == Some(&"macro") {
                            return Err(format!("line {bl}: nested macro is not allowed"));
                        }
                        if btoks.first() == Some(&"endmacro") {
                            if btoks.len() != 1 {
                                return Err(format!("line {bl}: endmacro takes no operands"));
                            }
                            closed = true;
                            i += 1;
                            break;
                        }
                        body.push((bl, bline));
                    }
                    i += 1;
                }
                if !closed {
                    return Err(format!("line {ln}: unterminated macro `{name}`"));
                }
                if body.is_empty() {
                    return Err(format!("line {ln}: macro `{name}` has an empty body"));
                }
                macros.push(MacroDef { name, params, body });
                continue;
            }
            if toks.first() == Some(&"endmacro") {
                return Err(format!("line {ln}: endmacro without a matching macro"));
            }
            main.push((ln, line));
        }
        i += 1;
    }
    Ok((macros, main))
}

fn push_op(st: &mut ParseState, ln: usize, op: Op) -> Result<(), String> {
    let top = st.stack.last_mut().unwrap();
    if top.2.len() >= MAX_OPS {
        return Err(format!("line {ln}: program exceeds {MAX_OPS} instructions"));
    }
    top.2.push(op);
    Ok(())
}

fn add_label(st: &mut ParseState, ln: usize, name: &str, expanded: bool) -> Result<(), String> {
    if expanded {
        return Err(format!("line {ln}: labels are not allowed inside macros"));
    }
    if st.stack.len() != 1 {
        return Err(format!("line {ln}: labels are not allowed inside repeat blocks"));
    }
    if !valid_ident(name) {
        return Err(format!("line {ln}: bad label name `{name}`"));
    }
    if st.labels.iter().any(|(l, _)| l == name) {
        return Err(format!("line {ln}: duplicate label `{name}`"));
    }
    let pos = st.stack.last().unwrap().2.len();
    st.labels.push((name.to_string(), pos));
    Ok(())
}

fn parse_instruction(op: &str, toks: &[&str], ln: usize) -> Result<Op, String> {
    let err = |m: String| format!("line {ln}: {m}");
    for t in &toks[1..] {
        if let Ok(r) = parse_reg(t) {
            if r == NREG - 1 {
                return Err(err(format!(
                    "r{} is reserved as the zero scratch for the data pseudo-op",
                    NREG - 1
                )));
            }
        }
    }
    let two = |opname: &str| -> Result<(usize, usize), String> {
        if toks.len() != 3 {
            return Err(err(format!("`{opname}` takes 2 operands")));
        }
        let a = parse_reg(toks[1]).map_err(&err)?;
        let b = parse_reg(toks[2]).map_err(&err)?;
        Ok((a, b))
    };
    let three = |opname: &str| -> Result<(usize, usize, usize), String> {
        if toks.len() != 4 {
            return Err(err(format!("`{opname}` takes 3 operands")));
        }
        let a = parse_reg(toks[1]).map_err(&err)?;
        let b = parse_reg(toks[2]).map_err(&err)?;
        let c = parse_reg(toks[3]).map_err(&err)?;
        Ok((a, b, c))
    };
    match op {
        "add" => {
            let (a, b) = two("add")?;
            if a == b {
                return Err(err("add dest == src is not bijective".into()));
            }
            Ok(Op::Add(a, b))
        }
        "sub" => {
            let (a, b) = two("sub")?;
            if a == b {
                return Err(err("sub dest == src is not bijective".into()));
            }
            Ok(Op::Sub(a, b))
        }
        "xor" => {
            let (a, b) = two("xor")?;
            if a == b {
                return Err(err("xor dest == src is not bijective".into()));
            }
            Ok(Op::Xor(a, b))
        }
        "swap" | "swapreg" => {
            let (a, b) = two(op)?;
            if a == b {
                return Err(err("swap with itself is a no-op".into()));
            }
            Ok(Op::Swap(a, b))
        }
        "addi" | "xori" => {
            if toks.len() != 3 {
                return Err(err(format!("`{op}` takes 2 operands")));
            }
            let a = parse_reg(toks[1]).map_err(&err)?;
            let k = parse_imm(toks[2]).map_err(&err)?;
            Ok(if op == "addi" { Op::AddI(a, k) } else { Op::XorI(a, k) })
        }
        "loadx" | "storex" => {
            if toks.len() != 3 {
                return Err(err(format!("`{op}` takes 2 operands")));
            }
            let a = parse_reg(toks[1]).map_err(&err)?;
            let m = parse_mem(toks[2]).map_err(&err)?;
            Ok(if op == "loadx" { Op::LoadX(a, m) } else { Op::StoreX(a, m) })
        }
        "tand" | "txor" => {
            let (a, b, c) = three(op)?;
            if a == b || a == c || b == c {
                return Err(err(format!("`{op}` needs three distinct registers")));
            }
            Ok(if op == "tand" { Op::Tand(a, b, c) } else { Op::Txor(a, b, c) })
        }
        "xshl" | "xshr" | "xrotl" | "xrotr" => {
            if toks.len() != 4 {
                return Err(err(format!("`{op}` takes 3 operands (rd, rs, imm)")));
            }
            let a = parse_reg(toks[1]).map_err(&err)?;
            let b = parse_reg(toks[2]).map_err(&err)?;
            if a == b {
                return Err(err(format!("{op} dest == src is not bijective")));
            }
            let k = parse_imm(toks[3]).map_err(&err)?;
            if !(0..=63).contains(&k) {
                return Err(err(format!("{op} count must be 0..=63, got {k}")));
            }
            let ku = k as u32;
            Ok(match op {
                "xshl" => Op::Xshl(a, b, ku),
                "xshr" => Op::Xshr(a, b, ku),
                "xrotl" => Op::Xrotl(a, b, ku),
                _ => Op::Xrotr(a, b, ku),
            })
        }
        "cswap" => {
            let (a, b, c) = three("cswap")?;
            if a == b {
                return Err(err("cswap with the same target register is a no-op".into()));
            }
            if c == a || c == b {
                return Err(err("cswap control must differ from swapped registers".into()));
            }
            Ok(Op::CSwap(a, b, c))
        }
        _ => Err(err(format!("unknown op or directive `{op}`"))),
    }
}

fn process_line(
    line: &str,
    ln: usize,
    macros: &[MacroDef],
    st: &mut ParseState,
    depth: usize,
    expanded: bool,
) -> Result<(), String> {
    let norm = line.replace(',', " ");
    let toks: Vec<&str> = norm.split_whitespace().collect();
    if toks.is_empty() {
        return Ok(());
    }
    // label on its own line: "foo:"
    if toks.len() == 1 && toks[0].ends_with(':') {
        let name = &toks[0][..toks[0].len() - 1];
        if name.is_empty() {
            return Err(format!("line {ln}: empty label"));
        }
        return add_label(st, ln, name, expanded);
    }
    // macro invocation
    if let Some(md) = macros.iter().find(|m| m.name == toks[0]) {
        if depth >= MAX_MACRO_DEPTH {
            return Err(format!("line {ln}: macro recursion deeper than {MAX_MACRO_DEPTH}"));
        }
        let args: Vec<&str> = toks[1..].to_vec();
        if args.len() != md.params.len() {
            return Err(format!(
                "line {ln}: macro `{}` takes {} argument(s), got {}",
                md.name,
                md.params.len(),
                args.len()
            ));
        }
        let before = st.stack.len();
        for (bl, bline) in &md.body {
            let mut expanded_line = bline.clone();
            for i in (0..md.params.len()).rev() {
                let pat = format!("${}", i + 1);
                if expanded_line.contains(&pat) {
                    expanded_line = expanded_line.replace(&pat, args[i]);
                }
            }
            process_line(&expanded_line, *bl, macros, st, depth + 1, true)
                .map_err(|e| format!("line {ln}: in macro `{}` invocation: {e}", md.name))?;
        }
        if st.stack.len() != before {
            return Err(format!("line {ln}: macro `{}` leaves an unbalanced repeat", md.name));
        }
        st.macro_calls += 1;
        return Ok(());
    }
    let err = |m: String| format!("line {ln}: {m}");
    match toks[0] {
        "macro" | "endmacro" => Err(err("misplaced macro directive".into())),
        "name" => {
            if toks.len() != 2 {
                return Err(err("`name` takes exactly one identifier".into()));
            }
            if !valid_ident(toks[1]) {
                return Err(err(format!("bad program name `{}`", toks[1])));
            }
            st.name = toks[1].to_string();
            Ok(())
        }
        "out" => {
            if toks.len() < 2 {
                return Err(err("`out` needs at least one field".into()));
            }
            for p in &toks[1..] {
                let f = parse_field(p).map_err(&err)?;
                if f == NREG - 1 {
                    return Err(err(format!(
                        "r{} is reserved as the zero scratch for the data pseudo-op",
                        NREG - 1
                    )));
                }
                st.outs.push(f);
            }
            Ok(())
        }
        "label" => {
            if toks.len() != 2 {
                return Err(err("label takes one name".into()));
            }
            add_label(st, ln, toks[1], expanded)
        }
        "repeat" | "rept" => {
            if toks.len() != 2 {
                return Err(err("repeat needs one count".into()));
            }
            let n: usize = toks[1]
                .parse()
                .map_err(|_| err(format!("bad repeat count `{}`", toks[1])))?;
            if n == 0 || n > 65536 {
                return Err(err("repeat count must be 1..=65536".into()));
            }
            if st.stack.len() >= 32 {
                return Err(err("repeat nesting is too deep".into()));
            }
            st.stack.push((n, ln, Vec::new()));
            Ok(())
        }
        "endrepeat" | "endr" => {
            if toks.len() != 1 {
                return Err(err("endrepeat takes no operands".into()));
            }
            if st.stack.len() < 2 {
                return Err(err("endrepeat without repeat".into()));
            }
            let (n, _rln, body) = st.stack.pop().unwrap();
            if body.is_empty() {
                return Err(err("empty repeat block".into()));
            }
            let top = st.stack.last_mut().unwrap();
            let add = body.len().saturating_mul(n);
            if top.2.len() + add > MAX_OPS {
                return Err(err(format!("expanded program exceeds {MAX_OPS} instructions")));
            }
            for _ in 0..n {
                top.2.extend(body.iter().copied());
            }
            Ok(())
        }
        "data" => {
            if toks.len() != 3 {
                return Err(err("data takes `mK, imm`".into()));
            }
            let m = parse_mem(toks[1]).map_err(&err)?;
            let k = parse_imm(toks[2]).map_err(&err)?;
            // r15 is the scratch register and is restored by the second xori.
            push_op(st, ln, Op::XorI(NREG - 1, k))?;
            push_op(st, ln, Op::StoreX(NREG - 1, m))?;
            push_op(st, ln, Op::XorI(NREG - 1, k))?;
            Ok(())
        }
        op => {
            let ins = parse_instruction(op, &toks, ln)?;
            push_op(st, ln, ins)
        }
    }
}

fn parse_program(src: &str, default_name: &str) -> Result<Program, String> {
    let (macros, main_lines) = collect_macros(src)?;
    if !valid_ident(default_name) {
        return Err(format!("bad default program name `{default_name}`"));
    }
    let mut st = ParseState {
        name: default_name.to_string(),
        outs: Vec::new(),
        labels: Vec::new(),
        stack: vec![(1, 0, Vec::new())],
        macro_calls: 0,
    };
    for (ln, line) in &main_lines {
        process_line(line, *ln, &macros, &mut st, 0, false)?;
    }
    if st.stack.len() != 1 {
        return Err("unterminated repeat block".into());
    }
    let (_n, _ln, ops) = st.stack.pop().unwrap();
    if ops.is_empty() {
        return Err("program has no instructions".into());
    }
    if ops.len() > MAX_OPS {
        return Err(format!("program exceeds {MAX_OPS} instructions"));
    }
    Ok(Program {
        name: st.name,
        outs: st.outs,
        labels: st.labels,
        ops,
        macro_count: macros.len(),
    })
}

fn forward_ops(p: &Program) -> [i64; NFIELDS] {
    let mut st = [0i64; NFIELDS];
    for op in &p.ops {
        op.apply(&mut st);
    }
    st
}

fn apply_forward(ops: &[Op], st: &mut [i64; NFIELDS]) {
    for op in ops {
        op.apply(st);
    }
}

fn apply_inverse(ops: &[Op], st: &mut [i64; NFIELDS]) {
    for op in ops.iter().rev() {
        op.invert().apply(st);
    }
}

fn inverse_state(p: &Program) -> [i64; NFIELDS] {
    let mut st = forward_ops(p);
    apply_inverse(&p.ops, &mut st);
    st
}

fn state_lines(prefix: &str, st: &[i64; NFIELDS], out: &mut Vec<String>) {
    let regs: Vec<String> = (0..NREG).map(|i| st[i].to_string()).collect();
    out.push(format!("state {} regs = {}", prefix, regs.join(" ")));
    for b in 0..(NMEM / 8) {
        let vals: Vec<String> = (0..8).map(|j| st[NREG + b * 8 + j].to_string()).collect();
        out.push(format!("state {} mem{} = {}", prefix, b, vals.join(" ")));
    }
}

fn eval_lines(p: &Program) -> (Vec<String>, i64) {
    let s0 = [0i64; NFIELDS];
    let s1 = forward_ops(p);
    let s2 = inverse_state(p);
    let mut diff = 0i64;
    for i in 0..NFIELDS {
        diff ^= s0[i] ^ s2[i];
    }
    let mut lines: Vec<String> = Vec::new();
    for &o in &p.outs {
        lines.push(format!("result {} = {}", field_name(o), s1[o]));
    }
    state_lines("boot", &s0, &mut lines);
    state_lines("fwd", &s1, &mut lines);
    state_lines("unboot", &s2, &mut lines);
    lines.push(format!("unboot diff = {}", diff));
    (lines, diff)
}

fn emit_cy(p: &Program, asm_rel: &str) -> String {
    let fname = format!("run_{}", p.name);
    let mut s = String::new();
    s.push_str(&format!(
        "// GENERATED by tools/revmachine.rs from {} — do not edit by hand.\n",
        asm_rel
    ));
    s.push_str("// Schema: revmachine.v1. Reversible Machine program: every update is\n");
    s.push_str("// a bijection on the 16-register / 64-cell word state; `uncall`\n");
    s.push_str("// un-boots the whole run.\n");
    s.push_str("// @budget garbage_bits 0\n");
    s.push_str("// @budget landauer_joules 0\n\n");
    s.push_str("struct Machine {\n");
    for r in 0..NREG {
        s.push_str(&format!("    r{}: i64,\n", r));
    }
    for m in 0..NMEM {
        s.push_str(&format!("    m{}: i64,\n", m));
    }
    s.push_str("}\n\n");
    s.push_str(&format!("rev host fn {}(st: Machine) -> Machine {{\n", fname));
    for i in 0..NFIELDS {
        let f = field_name(i);
        s.push_str(&format!("    var {} = st.{};\n", f, f));
    }
    s.push_str(&format!(
        "    // {} instructions, assembled from {}\n",
        p.ops.len(),
        asm_rel
    ));
    for op in &p.ops {
        s.push_str(&op.cy());
        s.push('\n');
    }
    s.push_str("    return Machine {\n");
    for i in 0..NFIELDS {
        let f = field_name(i);
        s.push_str(&format!("        {}: {},\n", f, f));
    }
    s.push_str("    };\n}\n\n");
    s.push_str("host fn main() -> i64 {\n");
    s.push_str("    let s0 = Machine {\n");
    for i in 0..NFIELDS {
        s.push_str(&format!("        {}: 0,\n", field_name(i)));
    }
    s.push_str("    };\n");
    s.push_str(&format!("    let s1 = {}(s0);\n", fname));
    s.push_str(&format!("    let s2 = uncall {}(s1);\n", fname));
    s.push_str("    var diff = 0;\n");
    for i in 0..NFIELDS {
        let f = field_name(i);
        s.push_str(&format!("    diff ^= bitxor(s0.{}, s2.{});\n", f, f));
    }
    for &o in &p.outs {
        let f = field_name(o);
        s.push_str(&format!("    print(\"result {} =\", s1.{});\n", f, f));
    }
    for (label, var) in [("boot", "s0"), ("fwd", "s1"), ("unboot", "s2")] {
        let regs: Vec<String> = (0..NREG).map(|i| format!("{}.r{}", var, i)).collect();
        s.push_str(&format!(
            "    print(\"state {} regs =\", {});\n",
            label,
            regs.join(", ")
        ));
        for b in 0..(NMEM / 8) {
            let mems: Vec<String> = (0..8)
                .map(|j| format!("{}.m{}", var, b * 8 + j))
                .collect();
            s.push_str(&format!(
                "    print(\"state {} mem{} =\", {});\n",
                label,
                b,
                mems.join(", ")
            ));
        }
    }
    s.push_str("    print(\"unboot diff =\", diff);\n");
    s.push_str("    return 1;\n");
    s.push_str("}\n");
    s
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn write_atomic(path: &str, data: &str) -> Result<(), String> {
    let tmp = format!("{}.tmp.{}", path, process::id());
    fs::write(&tmp, data).map_err(|e| format!("cannot write {}: {}", tmp, e))?;
    fs::rename(&tmp, path).map_err(|e| format!("cannot rename {}: {}", tmp, e))?;
    Ok(())
}

fn read_asm(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path, e))
}

fn stem_of(path: &str) -> String {
    std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("program")
        .to_string()
}

fn op_mix_counts(p: &Program) -> Vec<(&'static str, usize)> {
    let classes = [
        "add", "sub", "xor", "addi", "xori", "swap", "loadx", "storex", "tand", "txor",
        "xshl", "xshr", "xrotl", "xrotr", "cswap",
    ];
    classes
        .iter()
        .map(|c| (*c, p.ops.iter().filter(|o| o.class() == *c).count()))
        .collect()
}

fn print_usage() {
    println!("revmachine — reversible machine assembler, reference, fuzzer, bench");
    println!("usage:");
    println!("  revmachine gen    <program.asm> <out.cy> [--json]");
    println!("  revmachine eval   <program.asm> [--json]");
    println!("  revmachine disasm <program.asm>");
    println!("  revmachine check  <program.asm> [--json]");
    println!("  revmachine fuzz   [--cases N] [--seed S] [--json <path>]");
    println!("  revmachine bench  [--nets DIR] [--iters N] [--json <path>] [program.asm ...]");
    println!("  revmachine --help");
}

fn usage_error(msg: &str) -> i32 {
    eprintln!("revmachine: {}", msg);
    eprintln!("run `revmachine --help` for usage");
    2
}

fn cmd_gen(args: &[String]) -> i32 {
    let mut json = false;
    let mut pos: Vec<&String> = Vec::new();
    for a in args {
        if a == "--json" {
            json = true;
        } else if a == "--help" || a == "-h" {
            println!("usage: revmachine gen <program.asm> <out.cy> [--json]");
            return 0;
        } else if a.starts_with('-') {
            return usage_error(&format!("unknown option `{a}`"));
        } else {
            pos.push(a);
        }
    }
    if pos.len() != 2 {
        return usage_error("gen needs <program.asm> <out.cy>");
    }
    let asm_path = pos[0];
    let out_path = pos[1];
    let src = match read_asm(asm_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("revmachine: {e}");
            return 1;
        }
    };
    let stem = stem_of(asm_path);
    let p = match parse_program(&src, &stem) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("revmachine: {}: {}", asm_path, e);
            return 1;
        }
    };
    let rel = format!("programs/{}.asm", p.name);
    let cy = emit_cy(&p, &rel);
    if let Err(e) = write_atomic(out_path, &cy) {
        eprintln!("revmachine: {e}");
        return 1;
    }
    if json {
        println!(
            "{{\"schema_version\":\"{}\",\"program\":\"{}\",\"instructions\":{},\"fields\":{},\"labels\":{},\"macros\":{},\"kernel\":\"run_{}\",\"out\":\"{}\",\"bytes\":{}}}",
            SCHEMA,
            json_escape(&p.name),
            p.ops.len(),
            NFIELDS,
            p.labels.len(),
            p.macro_count,
            json_escape(&p.name),
            json_escape(out_path),
            cy.len()
        );
    } else {
        println!(
            "generated {} — {} instructions, {} fields, kernel run_{}",
            out_path,
            p.ops.len(),
            NFIELDS,
            p.name
        );
    }
    0
}

fn cmd_eval(args: &[String]) -> i32 {
    let mut json = false;
    let mut pos: Vec<&String> = Vec::new();
    for a in args {
        if a == "--json" {
            json = true;
        } else if a == "--help" || a == "-h" {
            println!("usage: revmachine eval <program.asm> [--json]");
            return 0;
        } else if a.starts_with('-') {
            return usage_error(&format!("unknown option `{a}`"));
        } else {
            pos.push(a);
        }
    }
    if pos.len() != 1 {
        return usage_error("eval needs <program.asm>");
    }
    let asm_path = pos[0];
    let src = match read_asm(asm_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("revmachine: {e}");
            return 1;
        }
    };
    let stem = stem_of(asm_path);
    let p = match parse_program(&src, &stem) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("revmachine: {}: {}", asm_path, e);
            return 1;
        }
    };
    let s1 = forward_ops(&p);
    let (lines, diff) = eval_lines(&p);
    if json {
        let results: Vec<String> = p
            .outs
            .iter()
            .map(|&o| {
                format!(
                    "{{\"field\":\"{}\",\"value\":{}}}",
                    field_name(o),
                    s1[o]
                )
            })
            .collect();
        println!(
            "{{\"schema_version\":\"{}\",\"program\":\"{}\",\"ok\":{},\"unboot_diff\":{},\"results\":[{}]}}",
            SCHEMA,
            json_escape(&p.name),
            if diff == 0 { "true" } else { "false" },
            diff,
            results.join(",")
        );
    } else {
        for l in &lines {
            println!("{}", l);
        }
    }
    if diff == 0 {
        0
    } else {
        eprintln!(
            "revmachine: reference round trip failed (unboot diff = {})",
            diff
        );
        1
    }
}

fn cmd_disasm(args: &[String]) -> i32 {
    if args.len() != 1 {
        return usage_error("disasm needs <program.asm>");
    }
    if args[0] == "--help" || args[0] == "-h" {
        println!("usage: revmachine disasm <program.asm>");
        return 0;
    }
    let src = match read_asm(&args[0]) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("revmachine: {e}");
            return 1;
        }
    };
    let stem = stem_of(&args[0]);
    let p = match parse_program(&src, &stem) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("revmachine: {}: {}", args[0], e);
            return 1;
        }
    };
    println!(
        "program {} — {} instructions, {} fields, {} labels, {} macros",
        p.name,
        p.ops.len(),
        NFIELDS,
        p.labels.len(),
        p.macro_count
    );
    for (i, op) in p.ops.iter().enumerate() {
        for (l, pos) in &p.labels {
            if *pos == i {
                println!("  {}:", l);
            }
        }
        println!("{:6}  {}", i, op.text());
    }
    0
}

fn cmd_check(args: &[String]) -> i32 {
    let mut json = false;
    let mut pos: Vec<&String> = Vec::new();
    for a in args {
        if a == "--json" {
            json = true;
        } else if a == "--help" || a == "-h" {
            println!("usage: revmachine check <program.asm> [--json]");
            return 0;
        } else if a.starts_with('-') {
            return usage_error(&format!("unknown option `{a}`"));
        } else {
            pos.push(a);
        }
    }
    if pos.len() != 1 {
        return usage_error("check needs <program.asm>");
    }
    let src = match read_asm(pos[0]) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("revmachine: {e}");
            return 1;
        }
    };
    let p = match parse_program(&src, &stem_of(pos[0])) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("revmachine: {}: {}", pos[0], e);
            return 1;
        }
    };
    let mix = op_mix_counts(&p);
    if json {
        let outs: Vec<String> = p
            .outs
            .iter()
            .map(|&o| format!("\"{}\"", field_name(o)))
            .collect();
        let labels: Vec<String> = p
            .labels
            .iter()
            .map(|(l, n)| format!("{{\"name\":\"{}\",\"index\":{}}}", json_escape(l), n))
            .collect();
        let mixj: Vec<String> = mix
            .iter()
            .filter(|(_, n)| *n > 0)
            .map(|(k, n)| format!("\"{}\":{}", k, n))
            .collect();
        println!(
            "{{\"schema_version\":\"{}\",\"program\":\"{}\",\"instructions\":{},\"fields\":{},\"macro_count\":{},\"outputs\":[{}],\"labels\":[{}],\"instruction_mix\":{{{}}}}}",
            SCHEMA,
            json_escape(&p.name),
            p.ops.len(),
            NFIELDS,
            p.macro_count,
            outs.join(","),
            labels.join(","),
            mixj.join(",")
        );
    } else {
        println!(
            "program {} — {} instructions, {} fields, {} labels, {} macros, ok",
            p.name,
            p.ops.len(),
            NFIELDS,
            p.labels.len(),
            p.macro_count
        );
    }
    0
}

fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    if x == 0 {
        x = 0x9E3779B97F4A7C15;
    }
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn rand_below(rng: &mut u64, n: usize) -> usize {
    (xorshift64(rng) % (n as u64)) as usize
}

fn distinct_regs(rng: &mut u64, k: usize) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    while out.len() < k {
        let r = rand_below(rng, NREG);
        if !out.contains(&r) {
            out.push(r);
        }
    }
    out
}

fn gen_random_program(rng: &mut u64, nops: usize) -> Vec<Op> {
    let mut ops = Vec::with_capacity(nops);
    for _ in 0..nops {
        match rand_below(rng, 15) {
            0 => {
                let r = distinct_regs(rng, 2);
                ops.push(Op::Add(r[0], r[1]));
            }
            1 => {
                let r = distinct_regs(rng, 2);
                ops.push(Op::Sub(r[0], r[1]));
            }
            2 => {
                let r = distinct_regs(rng, 2);
                ops.push(Op::Xor(r[0], r[1]));
            }
            3 => {
                let a = rand_below(rng, NREG);
                ops.push(Op::AddI(a, xorshift64(rng) as i64));
            }
            4 => {
                let a = rand_below(rng, NREG);
                ops.push(Op::XorI(a, xorshift64(rng) as i64));
            }
            5 => {
                let r = distinct_regs(rng, 2);
                ops.push(Op::Swap(r[0], r[1]));
            }
            6 => {
                let a = rand_below(rng, NREG);
                let m = rand_below(rng, NMEM);
                ops.push(Op::LoadX(a, m));
            }
            7 => {
                let a = rand_below(rng, NREG);
                let m = rand_below(rng, NMEM);
                ops.push(Op::StoreX(a, m));
            }
            8 => {
                let r = distinct_regs(rng, 3);
                ops.push(Op::Tand(r[0], r[1], r[2]));
            }
            9 => {
                let r = distinct_regs(rng, 3);
                ops.push(Op::Txor(r[0], r[1], r[2]));
            }
            10 => {
                let r = distinct_regs(rng, 2);
                let k = 1 + rand_below(rng, 63) as u32;
                ops.push(Op::Xshl(r[0], r[1], k));
            }
            11 => {
                let r = distinct_regs(rng, 2);
                let k = 1 + rand_below(rng, 63) as u32;
                ops.push(Op::Xshr(r[0], r[1], k));
            }
            12 => {
                let r = distinct_regs(rng, 2);
                let k = 1 + rand_below(rng, 63) as u32;
                ops.push(Op::Xrotl(r[0], r[1], k));
            }
            13 => {
                let r = distinct_regs(rng, 2);
                let k = 1 + rand_below(rng, 63) as u32;
                ops.push(Op::Xrotr(r[0], r[1], k));
            }
            _ => {
                let r = distinct_regs(rng, 3);
                ops.push(Op::CSwap(r[0], r[1], r[2]));
            }
        }
    }
    ops
}

fn run_fuzz(cases: usize, seed: u64) -> (usize, usize, usize) {
    let mut rng = seed;
    if rng == 0 {
        rng = 1;
    }
    let mut total_ops = 0usize;
    let mut failures = 0usize;
    for _ in 0..cases {
        let nops = 20 + rand_below(&mut rng, 61);
        let ops = gen_random_program(&mut rng, nops);
        total_ops += ops.len();
        let mut s = [0i64; NFIELDS];
        for i in 0..NFIELDS {
            s[i] = xorshift64(&mut rng) as i64;
        }
        let initial = s;
        apply_forward(&ops, &mut s);
        apply_inverse(&ops, &mut s);
        if s != initial {
            failures += 1;
            continue;
        }
        // zero-state roundtrip as well
        let mut z = [0i64; NFIELDS];
        apply_forward(&ops, &mut z);
        apply_inverse(&ops, &mut z);
        if z != [0i64; NFIELDS] {
            failures += 1;
            continue;
        }
        // single-op inverse check on one random state
        let mut probe = initial;
        let pick = rand_below(&mut rng, ops.len());
        let op = ops[pick];
        let before = probe;
        op.apply(&mut probe);
        op.invert().apply(&mut probe);
        if probe != before {
            failures += 1;
        }
    }
    (cases, total_ops, failures)
}

fn cmd_fuzz(args: &[String]) -> i32 {
    let mut cases: usize = 200;
    let mut seed: u64 = 1;
    let mut json_path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--cases" => {
                i += 1;
                if i >= args.len() {
                    return usage_error("--cases needs a value");
                }
                cases = match args[i].parse() {
                    Ok(v) if v >= 1 && v <= 5000 => v,
                    _ => return usage_error("--cases must be 1..=5000"),
                };
            }
            "--seed" => {
                i += 1;
                if i >= args.len() {
                    return usage_error("--seed needs a value");
                }
                seed = match args[i].parse() {
                    Ok(v) => v,
                    Err(_) => return usage_error("--seed must be an integer"),
                };
            }
            "--json" => {
                i += 1;
                if i >= args.len() {
                    return usage_error("--json needs a path");
                }
                json_path = Some(args[i].clone());
            }
            "--help" | "-h" => {
                println!("usage: revmachine fuzz [--cases N] [--seed S] [--json <path>]");
                return 0;
            }
            other => return usage_error(&format!("unknown fuzz option `{other}`")),
        }
        i += 1;
    }
    let (c, total, fail) = run_fuzz(cases, seed);
    let report = format!(
        "{{\"schema_version\":\"{}\",\"kind\":\"fuzz\",\"seed\":{},\"cases\":{},\"total_ops\":{},\"failures\":{},\"status\":\"{}\"}}",
        SCHEMA,
        seed,
        c,
        total,
        fail,
        if fail == 0 { "pass" } else { "fail" }
    );
    if let Some(path) = &json_path {
        if let Err(e) = write_atomic(path, &(report.clone() + "\n")) {
            eprintln!("revmachine: {e}");
            return 1;
        }
    }
    if fail == 0 {
        println!(
            "PASS fuzz · cases={} ops={} seed={} failures=0",
            c, total, seed
        );
        0
    } else {
        eprintln!("FAIL fuzz · failures={} of cases={}", fail, c);
        1
    }
}

fn json_field_str(s: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = s.find(&pat)?;
    let rest = s[i + pat.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    if let Some(r) = rest.strip_prefix('"') {
        let end = r.find('"')?;
        Some(r[..end].to_string())
    } else {
        let end = rest
            .find(|c: char| c == ',' || c == '}' || c == '\n' || c.is_whitespace())
            .unwrap_or(rest.len());
        Some(rest[..end].to_string())
    }
}

fn json_number_field(s: &str, key: &str) -> Option<f64> {
    json_field_str(s, key)?.parse::<f64>().ok()
}

fn cmd_bench(args: &[String]) -> i32 {
    let mut nets: Option<String> = None;
    let mut json_path: Option<String> = None;
    let mut iters: usize = 20;
    let mut pos: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--nets" => {
                i += 1;
                if i >= args.len() {
                    return usage_error("--nets needs a directory");
                }
                nets = Some(args[i].clone());
            }
            "--iters" => {
                i += 1;
                if i >= args.len() {
                    return usage_error("--iters needs a value");
                }
                iters = match args[i].parse() {
                    Ok(v) if v >= 1 && v <= 1_000_000 => v,
                    _ => return usage_error("--iters must be 1..=1000000"),
                };
            }
            "--json" => {
                i += 1;
                if i >= args.len() {
                    return usage_error("--json needs a path");
                }
                json_path = Some(args[i].clone());
            }
            "--help" | "-h" => {
                println!(
                    "usage: revmachine bench [--nets DIR] [--iters N] [--json <path>] [program.asm ...]"
                );
                return 0;
            }
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown bench option `{other}`"));
            }
            other => pos.push(other.to_string()),
        }
        i += 1;
    }
    if pos.is_empty() {
        let mut found: Vec<String> = Vec::new();
        if let Ok(rd) = fs::read_dir("programs") {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()) == Some("asm") {
                    if let Some(s) = p.to_str() {
                        found.push(s.to_string());
                    }
                }
            }
        }
        found.sort();
        if found.is_empty() {
            return usage_error("no programs found (pass program.asm paths)");
        }
        pos = found;
    }
    let mut entries: Vec<String> = Vec::new();
    let mut human: Vec<String> = Vec::new();
    let mut total_instr = 0usize;
    let mut total_gates: i64 = 0;
    for path in &pos {
        let src = match read_asm(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("revmachine: {e}");
                return 1;
            }
        };
        let t_parse = Instant::now();
        let p = match parse_program(&src, &stem_of(path)) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("revmachine: {}: {}", path, e);
                return 1;
            }
        };
        let parse_ns = t_parse.elapsed().as_nanos();
        let t_eval = Instant::now();
        let mut st = [0i64; NFIELDS];
        for _ in 0..iters {
            apply_forward(&p.ops, &mut st);
            apply_inverse(&p.ops, &mut st);
        }
        let eval_ns = t_eval.elapsed().as_nanos().max(1);
        let _ = std::hint::black_box(&st);
        let ok = st.iter().all(|&x| x == 0);
        let ops_count = iters.saturating_mul(2).saturating_mul(p.ops.len());
        let ops_per_sec = ops_count as f64 / (eval_ns as f64 / 1e9);
        total_instr += p.ops.len();
        let mut gates_json = "null".to_string();
        let mut garbage_json = "null".to_string();
        if let Some(dir) = &nets {
            let sp = format!("{}/machine_{}.summary.json", dir, p.name);
            if let Ok(txt) = fs::read_to_string(&sp) {
                if let Some(g) = json_number_field(&txt, "gates") {
                    total_gates += g as i64;
                    gates_json = format!("{}", g as i64);
                }
                if let Some(gb) = json_number_field(&txt, "garbage_bits_max") {
                    garbage_json = format!("{}", gb as i64);
                }
            }
        }
        entries.push(format!(
            "{{\"program\":\"{}\",\"asm\":\"{}\",\"instructions\":{},\"gates\":{},\"garbage_bits_max\":{},\"parse_ns\":{},\"eval_ns\":{},\"iterations\":{},\"ops_per_sec\":{:.3},\"roundtrip_ok\":{}}}",
            json_escape(&p.name),
            json_escape(path),
            p.ops.len(),
            gates_json,
            garbage_json,
            parse_ns,
            eval_ns,
            iters,
            ops_per_sec,
            if ok { "true" } else { "false" }
        ));
        human.push(format!(
            "bench {} instructions={} gates={} ops/sec={:.3} roundtrip={}",
            p.name,
            p.ops.len(),
            gates_json,
            ops_per_sec,
            if ok { "ok" } else { "FAIL" }
        ));
        if !ok {
            eprintln!("revmachine: bench roundtrip failed for {}", p.name);
            return 1;
        }
    }
    let report = format!(
        "{{\"schema_version\":\"{}\",\"kind\":\"bench\",\"iterations\":{},\"program_count\":{},\"total_instructions\":{},\"total_gates\":{},\"programs\":[{}]}}",
        SCHEMA,
        iters,
        pos.len(),
        total_instr,
        total_gates,
        entries.join(",")
    );
    if let Some(path) = &json_path {
        if let Err(e) = write_atomic(path, &(report.clone() + "\n")) {
            eprintln!("revmachine: {e}");
            return 1;
        }
    }
    for l in human {
        println!("{}", l);
    }
    0
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        process::exit(2);
    }
    let code = match args[0].as_str() {
        "--help" | "-h" | "help" => {
            print_usage();
            0
        }
        "gen" => cmd_gen(&args[1..]),
        "eval" => cmd_eval(&args[1..]),
        "disasm" => cmd_disasm(&args[1..]),
        "check" => cmd_check(&args[1..]),
        "fuzz" => cmd_fuzz(&args[1..]),
        "bench" => cmd_bench(&args[1..]),
        other => {
            eprintln!("revmachine: unknown command `{other}`");
            print_usage();
            2
        }
    };
    process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> Result<Program, String> {
        parse_program(src, "t")
    }

    #[test]
    fn test_macros_labels_and_data() {
        let src = "\
name t
out r0 m3
macro inc x
  addi $1, 1
endmacro
start:
  inc r0
  inc r0
data m3, 0x55
done:
  xrotl r1, r0, 7
";
        let p = parse(src).unwrap();
        assert_eq!(p.ops.len(), 2 + 3 + 1);
        assert_eq!(p.labels, vec![("start".to_string(), 0), ("done".to_string(), 5)]);
        assert_eq!(p.macro_count, 1);
        assert_eq!(p.outs, vec![0, NREG + 3]);
        assert_eq!(p.ops[0], Op::AddI(0, 1));
    }

    #[test]
    fn test_data_uses_zero_scratch() {
        let p = parse("name d\ndata m5, 77\nxori r0, 9\n").unwrap();
        assert_eq!(p.ops.len(), 4);
        let mut st = [0i64; NFIELDS];
        st[3] = 999;
        apply_forward(&p.ops, &mut st);
        assert_eq!(st[15], 0);
        assert_eq!(st[NREG + 5], 77);
        assert_eq!(st[0], 9);
        apply_inverse(&p.ops, &mut st);
        assert_eq!(st, {
            let mut z = [0i64; NFIELDS];
            z[3] = 999;
            z
        });
        assert!(parse("name d\nadd r0, r15\n").is_err());
        assert!(parse("name d\ncswap r0, r1, r15\n").is_err());
        assert!(parse("name d\nodata\nout r15\n").is_err());
    }

    #[test]
    fn test_cswap_is_involution() {
        let ops = vec![Op::CSwap(0, 1, 2)];
        let mut st = [0i64; NFIELDS];
        st[0] = 11;
        st[1] = 22;
        st[2] = 1;
        let before = st;
        apply_forward(&ops, &mut st);
        assert_eq!(st[0], 22);
        assert_eq!(st[1], 11);
        apply_inverse(&ops, &mut st);
        assert_eq!(st, before);
        // even control => identity
        st[2] = 2;
        let before2 = st;
        apply_forward(&ops, &mut st);
        assert_eq!(st, before2);
    }

    #[test]
    fn test_random_program_roundtrip_and_inverse() {
        for seed in 1..20u64 {
            let mut rng = seed;
            let ops = gen_random_program(&mut rng, 80);
            let mut st = [0i64; NFIELDS];
            for i in 0..NFIELDS {
                st[i] = xorshift64(&mut rng) as i64;
            }
            let before = st;
            apply_forward(&ops, &mut st);
            apply_inverse(&ops, &mut st);
            assert_eq!(st, before, "seed {seed}");
            for op in &ops {
                let mut probe = before;
                op.apply(&mut probe);
                op.invert().apply(&mut probe);
                assert_eq!(probe, before, "op {op:?}");
            }
        }
    }

    #[test]
    fn test_fuzz_report_is_clean_and_deterministic() {
        let a = run_fuzz(12, 7);
        let b = run_fuzz(12, 7);
        assert_eq!(a, b);
        assert_eq!(a.0, 12);
        assert_eq!(a.2, 0);
    }

    #[test]
    fn test_rejects_bad_programs() {
        assert!(parse("name bad\nadd r1, r1\n").is_err());
        assert!(parse("name bad\nxor r3, r3\n").is_err());
        assert!(parse("name bad\ncswap r1, r1, r2\n").is_err());
        assert!(parse("name bad\ncswap r1, r2, r1\n").is_err());
        assert!(parse("name bad\nxrotl r1, r1, 3\n").is_err());
        assert!(parse("name bad\nxrotl r1, r2, 64\n").is_err());
        assert!(parse("name bad\ndata m99, 1\n").is_err());
        assert!(parse("name bad\nlabel a\nlabel a\n").is_err());
        assert!(parse("name bad\nrepeat 2\nlabel a\nendrepeat\n").is_err());
        assert!(parse("name bad\nbogus r0\n").is_err());
        assert!(parse("name bad\nrepeat 2\nadd r0, r1\n").is_err());
        assert!(parse("name bad\nmacro m x\naddi $1, 1\n").is_err());
        assert!(parse("name bad\nmacro m x\naddi $1, 1\nendmacro\nm r0, r1\n").is_err());
        assert!(parse("name bad\ntand r1, r2, r2\n").is_err());
        assert!(parse("name bad\nname also\n").is_err());
    }

    #[test]
    fn test_json_escape() {
        assert_eq!(json_escape("a\"b\\c\n"), "a\\\"b\\\\c\\n");
    }
}
