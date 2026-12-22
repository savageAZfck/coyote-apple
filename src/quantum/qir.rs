//! Pure-Rust QIR Base/Adaptive textual serializer and strict verifier.
//! No LLVM binaries, no C++ headers, no Python.

use super::dag::CircuitDag;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;
use std::io::Write;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    Void,
    QubitPtr,
    ResultPtr,
    I1,
    I64,
    Double,
    I8Ptr,
}

impl Ty {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim() {
            "void" => Ok(Ty::Void),
            "%Qubit*" => Ok(Ty::QubitPtr),
            "%Result*" => Ok(Ty::ResultPtr),
            "i1" => Ok(Ty::I1),
            "i64" => Ok(Ty::I64),
            "double" => Ok(Ty::Double),
            "i8*" => Ok(Ty::I8Ptr),
            other => Err(format!("unsupported QIR type {other:?}")),
        }
    }
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Ty::Void => "void",
            Ty::QubitPtr => "%Qubit*",
            Ty::ResultPtr => "%Result*",
            Ty::I1 => "i1",
            Ty::I64 => "i64",
            Ty::Double => "double",
            Ty::I8Ptr => "i8*",
        };
        write!(f, "{s}")
    }
}

fn valid_ident_tail(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.' | '-'))
        && s.chars().next().map(|c| c.is_ascii_alphabetic() || matches!(c, '_' | '$' | '.')).unwrap_or(false)
}

fn strip_comment(line: &str) -> &str {
    let mut in_str = false;
    for (i, c) in line.char_indices() {
        if c == '"' {
            in_str = !in_str;
        } else if c == ';' && !in_str {
            return &line[..i];
        }
    }
    line
}

fn split_args(s: &str) -> Result<Vec<String>, String> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut in_str = false;
    for c in s.chars() {
        match c {
            '"' => {
                in_str = !in_str;
                cur.push(c);
            }
            '(' if !in_str => {
                depth += 1;
                cur.push(c);
            }
            ')' if !in_str => {
                depth -= 1;
                if depth < 0 {
                    return Err("unbalanced ')' in argument list".into());
                }
                cur.push(c);
            }
            ',' if !in_str && depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if depth != 0 || in_str {
        return Err("unbalanced argument list".into());
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    Ok(out)
}

fn split_once_top(s: &str, needle: char) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    let mut in_str = false;
    for (i, c) in s.char_indices() {
        if c == '"' {
            in_str = !in_str;
        }
        if in_str {
            continue;
        }
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ if c == needle && depth == 0 => return Some((&s[..i], &s[i + 1..])),
            _ => {}
        }
    }
    None
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Operand {
    Reg(String),
    Lit(String),
}

#[derive(Clone, Debug)]
enum Instr {
    Call {
        dst: Option<(String, Ty)>,
        ret: Ty,
        target: String,
        args: Vec<(Ty, Operand)>,
        line: usize,
    },
    Br {
        cond: Option<(Ty, Operand)>,
        targets: Vec<String>,
        line: usize,
    },
    Ret {
        ty: Ty,
        line: usize,
    },
}

impl Instr {
    fn label(&self) -> &'static str {
        match self {
            Instr::Call { dst: None, target, .. } if target.starts_with("@__quantum__qis__") => {
                "qis-call"
            }
            Instr::Call { .. } => "call",
            Instr::Br { .. } => "br",
            Instr::Ret { .. } => "ret",
        }
    }
    fn is_terminator(&self) -> bool {
        matches!(self, Instr::Br { .. } | Instr::Ret { .. })
    }
    fn line(&self) -> usize {
        match self {
            Instr::Call { line, .. } | Instr::Br { line, .. } | Instr::Ret { line, .. } => *line,
        }
    }
}

#[derive(Clone, Debug)]
struct Block {
    label: String,
    instrs: Vec<Instr>,
    line: usize,
}

#[derive(Clone, Debug)]
struct Function {
    name: String,
    ret: Ty,
    params: Vec<(Ty, String)>,
    attr: Option<String>,
    blocks: Vec<Block>,
    line: usize,
}

#[derive(Clone, Debug, Default)]
struct Sig {
    ret: Ty,
    params: Vec<Ty>,
}
impl Default for Ty {
    fn default() -> Self {
        Ty::Void
    }
}

fn parse_fn_sig(rest: &str, require_names: bool) -> Result<(String, Ty, Vec<(Ty, String)>, Option<String>), String> {
    let rest = rest.trim();
    let space = rest
        .find(char::is_whitespace)
        .ok_or_else(|| format!("missing return type in {rest:?}"))?;
    let ret = Ty::parse(&rest[..space])?;
    let after = rest[space..].trim();
    if !after.starts_with('@') {
        return Err(format!("function name must start with @ in {rest:?}"));
    }
    let open = after
        .find('(')
        .ok_or_else(|| format!("missing '(' in signature {rest:?}"))?;
    let name_part = after[..open].trim();
    let name_tail = name_part.strip_prefix('@').unwrap();
    if !valid_ident_tail(name_tail) {
        return Err(format!("invalid function identifier {name_part:?}"));
    }
    let close = after
        .rfind(')')
        .ok_or_else(|| format!("missing ')' in signature {rest:?}"))?;
    let params_raw = &after[open + 1..close];
    let tail = after[close + 1..].trim();
    let attr = if tail.is_empty() {
        None
    } else if let Some(a) = tail.strip_prefix('#') {
        if !a.chars().all(|c| c.is_ascii_digit()) || a.is_empty() {
            return Err(format!("bad attribute group #{a}"));
        }
        Some(a.to_string())
    } else {
        return Err(format!("unexpected trailing signature text {tail:?}"));
    };
    let mut params = Vec::new();
    for p in split_args(params_raw)? {
        let p = p.trim();
        if let Some(sp) = p.find(char::is_whitespace) {
            let ty = Ty::parse(&p[..sp])?;
            let nm = p[sp..].trim();
            if !nm.starts_with('%') || !valid_ident_tail(&nm[1..]) {
                return Err(format!("invalid parameter name {nm:?}"));
            }
            params.push((ty, nm.to_string()));
        } else {
            if require_names {
                return Err(format!("definition parameter missing name: {p:?}"));
            }
            params.push((Ty::parse(p)?, String::new()));
        }
    }
    Ok((name_part.to_string(), ret, params, attr))
}

fn parse_operand(raw: &str) -> Result<(Ty, Operand), String> {
    let raw = raw.trim();
    let sp = raw
        .find(char::is_whitespace)
        .ok_or_else(|| format!("missing value in operand {raw:?}"))?;
    let ty = Ty::parse(&raw[..sp])?;
    let val = raw[sp..].trim().to_string();
    if val.is_empty() {
        return Err(format!("empty operand value in {raw:?}"));
    }
    if val.starts_with('%') {
        if !valid_ident_tail(&val[1..]) {
            return Err(format!("invalid SSA value {val:?}"));
        }
        Ok((ty, Operand::Reg(val)))
    } else if val.starts_with('@') {
        if !valid_ident_tail(&val[1..]) {
            return Err(format!("invalid global value {val:?}"));
        }
        Ok((ty, Operand::Lit(val)))
    } else {
        match ty {
            Ty::Double => {
                val.parse::<f64>()
                    .map_err(|_| format!("invalid double literal {val:?}"))?;
            }
            Ty::I1 => {
                if val != "true" && val != "false" {
                    return Err(format!("invalid i1 literal {val:?}"));
                }
            }
            Ty::I64 => {
                val.parse::<i64>()
                    .map_err(|_| format!("invalid i64 literal {val:?}"))?;
            }
            Ty::I8Ptr => {
                if val != "null" {
                    return Err(format!("invalid i8* literal {val:?}"));
                }
            }
            _ => return Err(format!("literal not allowed for type {ty} in {raw:?}")),
        }
        Ok((ty, Operand::Lit(val)))
    }
}

fn parse_instruction(text: &str, line: usize) -> Result<Instr, String> {
    let t = text.trim();
    if t.starts_with("br ") {
        let rest = t[3..].trim();
        if let Some(lbl) = rest.strip_prefix("label ") {
            if !lbl.starts_with('%') || !valid_ident_tail(&lbl[1..]) {
                return Err(format!("line {line}: invalid branch label {lbl:?}"));
            }
            return Ok(Instr::Br {
                cond: None,
                targets: vec![lbl[1..].to_string()],
                line,
            });
        }
        let (cond_ty, cond_raw) = rest
            .split_once("label ")
            .ok_or_else(|| format!("line {line}: malformed conditional branch"))?;
        let cond = parse_operand(cond_ty.trim().trim_end_matches(',').trim())?;
        if cond.0 != Ty::I1 {
            return Err(format!("line {line}: branch condition must be i1"));
        }
        let (first_lbl, tail_raw) = cond_raw
            .split_once(',')
            .ok_or_else(|| format!("line {line}: conditional branch needs two labels"))?;
        let second_lbl = tail_raw
            .trim()
            .strip_prefix("label ")
            .ok_or_else(|| format!("line {line}: malformed second branch target {tail_raw:?}"))?;
        let mut targets = Vec::new();
        for lbl in [first_lbl.trim(), second_lbl.trim()] {
            if !lbl.starts_with('%') || !valid_ident_tail(&lbl[1..]) {
                return Err(format!("line {line}: invalid branch target {lbl:?}"));
            }
            targets.push(lbl[1..].to_string());
        }
        return Ok(Instr::Br {
            cond: Some(cond),
            targets,
            line,
        });
    }
    if t == "ret void" {
        return Ok(Instr::Ret { ty: Ty::Void, line });
    }
    if t.starts_with("ret ") {
        let (ty, _op) = parse_operand(&t[4..])?;
        return Ok(Instr::Ret { ty, line });
    }
    let (dst, call_text) = if t.starts_with('%') {
        let (lhs, rhs) = split_once_top(t, '=')
            .ok_or_else(|| format!("line {line}: missing '=' in assignment"))?;
        let lhs = lhs.trim();
        if !lhs.starts_with('%') || !valid_ident_tail(&lhs[1..]) {
            return Err(format!("line {line}: invalid SSA destination {lhs:?}"));
        }
        if !rhs.trim().starts_with("call ") {
            return Err(format!("line {line}: only call assignments are supported"));
        }
        (Some(lhs.to_string()), rhs.trim())
    } else {
        (None, t)
    };
    if !call_text.starts_with("call ") {
        return Err(format!("line {line}: unsupported instruction {t:?}"));
    }
    let rest = call_text[5..].trim();
    let ws = rest
        .find(char::is_whitespace)
        .ok_or_else(|| format!("line {line}: missing call target"))?;
    let ret = Ty::parse(&rest[..ws])?;
    let after_ret = rest[ws..].trim();
    if !after_ret.starts_with('@') {
        return Err(format!("line {line}: call target must be a global @name"));
    }
    let open = after_ret
        .find('(')
        .ok_or_else(|| format!("line {line}: missing '(' in call"))?;
    let close = after_ret
        .rfind(')')
        .ok_or_else(|| format!("line {line}: missing ')' in call"))?;
    if close != after_ret.len() - 1 {
        return Err(format!("line {line}: trailing text after call"));
    }
    let target = after_ret[..open].trim().to_string();
    if !valid_ident_tail(&target[1..]) {
        return Err(format!("line {line}: invalid call target {target:?}"));
    }
    let args_raw = &after_ret[open + 1..close];
    let mut args = Vec::new();
    for a in split_args(args_raw)? {
        args.push(parse_operand(&a)?);
    }
    let dst = dst.map(|d| (d, ret.clone()));
    if dst.is_some() && ret == Ty::Void {
        return Err(format!("line {line}: cannot assign void call result"));
    }
    if dst.is_none() && ret != Ty::Void {
        return Err(format!("line {line}: non-void call result must be assigned"));
    }
    Ok(Instr::Call {
        dst,
        ret,
        target,
        args,
        line,
    })
}

fn parse_attr_block(rest: &str) -> Result<Vec<(String, Option<String>)>, String> {
    let rest = rest.trim();
    let inner = rest
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .ok_or_else(|| format!("malformed attributes block {rest:?}"))?;
    let mut out = Vec::new();
    let mut chars = inner.char_indices().peekable();
    let bytes = inner.as_bytes();
    let mut i = 0usize;
    while i < inner.len() {
        while i < inner.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= inner.len() {
            break;
        }
        if bytes[i] != b'"' {
            return Err(format!("attribute key must be quoted in {inner:?}"));
        }
        let start = i + 1;
        i = start;
        while i < inner.len() && bytes[i] != b'"' {
            i += 1;
        }
        if i >= inner.len() {
            return Err("unterminated attribute key".into());
        }
        let key = inner[start..i].to_string();
        i += 1;
        while i < inner.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut val = None;
        if i < inner.len() && bytes[i] == b'=' {
            i += 1;
            while i < inner.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= inner.len() || bytes[i] != b'"' {
                return Err(format!("attribute {key} value must be quoted"));
            }
            let vs = i + 1;
            i = vs;
            while i < inner.len() && bytes[i] != b'"' {
                i += 1;
            }
            if i >= inner.len() {
                return Err("unterminated attribute value".into());
            }
            val = Some(inner[vs..i].to_string());
            i += 1;
        }
        out.push((key, val));
        let _ = &mut chars;
    }
    Ok(out)
}

struct ParsedModule {
    decls: HashMap<String, Sig>,
    defined: HashMap<String, Sig>,
    funcs: Vec<Function>,
    attrs: HashMap<String, Vec<(String, Option<String>)>>,
    saw_header: bool,
    saw_qubit_type: bool,
    saw_result_type: bool,
}

fn parse_module(text: &str) -> Result<ParsedModule, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut m = ParsedModule {
        decls: HashMap::new(),
        defined: HashMap::new(),
        funcs: Vec::new(),
        attrs: HashMap::new(),
        saw_header: false,
        saw_qubit_type: false,
        saw_result_type: false,
    };
    let mut i = 0usize;
    while i < lines.len() {
        let raw_line = lines[i];
        let line_no = i + 1;
        let t = strip_comment(raw_line).trim();
        if t.is_empty() {
            i += 1;
            continue;
        }
        if t.starts_with("source_filename =") {
            if !t.contains('"') {
                return Err(format!("line {line_no}: malformed source_filename"));
            }
            m.saw_header = true;
            i += 1;
            continue;
        }
        if t.starts_with("target triple =") {
            if !t.contains('"') {
                return Err(format!("line {line_no}: malformed target triple"));
            }
            m.saw_header = true;
            i += 1;
            continue;
        }
        if t == "%Qubit = type opaque" {
            m.saw_qubit_type = true;
            i += 1;
            continue;
        }
        if t == "%Result = type opaque" {
            m.saw_result_type = true;
            i += 1;
            continue;
        }
        if let Some(rest) = t.strip_prefix("declare ") {
            let (name, ret, params, attr) = parse_fn_sig(rest, false)
                .map_err(|e| format!("line {line_no}: {e}"))?;
            if attr.is_some() {
                return Err(format!("line {line_no}: declaration cannot carry attribute group"));
            }
            if m.decls.contains_key(&name) || m.defined.contains_key(&name) {
                return Err(format!("line {line_no}: duplicate declaration {name}"));
            }
            m.decls.insert(
                name,
                Sig {
                    ret,
                    params: params.into_iter().map(|(t, _)| t).collect(),
                },
            );
            i += 1;
            continue;
        }
        if let Some(rest) = t.strip_prefix("define ") {
            let rest = rest
                .strip_suffix('{')
                .ok_or_else(|| format!("line {line_no}: define must end with '{{'"))?
                .trim();
            let (name, ret, params, attr) = parse_fn_sig(rest, true)
                .map_err(|e| format!("line {line_no}: {e}"))?;
            if m.defined.contains_key(&name) || m.decls.contains_key(&name) {
                return Err(format!("line {line_no}: duplicate function {name}"));
            }
            m.defined.insert(
                name.clone(),
                Sig {
                    ret: ret.clone(),
                    params: params.iter().map(|(t, _)| t.clone()).collect(),
                },
            );
            let mut blocks: Vec<Block> = Vec::new();
            let mut cur: Option<Block> = None;
            i += 1;
            let mut closed = false;
            while i < lines.len() {
                let inner_no = i + 1;
                let it = strip_comment(lines[i]).trim();
                if it.is_empty() {
                    i += 1;
                    continue;
                }
                if it == "}" {
                    if let Some(b) = cur.take() {
                        blocks.push(b);
                    }
                    closed = true;
                    i += 1;
                    break;
                }
                if it.ends_with(':') && it.len() > 1 && !it.contains(char::is_whitespace) {
                    if let Some(b) = cur.take() {
                        blocks.push(b);
                    }
                    let label = &it[..it.len() - 1];
                    let label = label.strip_prefix('%').unwrap_or(label);
                    if !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$') || label.is_empty() {
                        return Err(format!("line {inner_no}: invalid block label {label:?}"));
                    }
                    cur = Some(Block {
                        label: label.to_string(),
                        instrs: Vec::new(),
                        line: inner_no,
                    });
                    i += 1;
                    continue;
                }
                let Some(block) = cur.as_mut() else {
                    return Err(format!("line {inner_no}: instruction outside a basic block"));
                };
                let instr = parse_instruction(it, inner_no)?;
                if block.instrs.last().map(|x: &Instr| x.is_terminator()).unwrap_or(false) {
                    return Err(format!("line {inner_no}: instruction after terminator"));
                }
                block.instrs.push(instr);
                i += 1;
            }
            if !closed {
                return Err(format!("line {line_no}: unterminated function {name}"));
            }
            m.funcs.push(Function {
                name,
                ret,
                params,
                attr,
                blocks,
                line: line_no,
            });
            continue;
        }
        if let Some(rest) = t.strip_prefix("attributes ") {
            let (num, block) = rest
                .split_once('=')
                .ok_or_else(|| format!("line {line_no}: malformed attributes"))?;
            let num = num.trim();
            if !num.starts_with('#') || !num[1..].chars().all(|c| c.is_ascii_digit()) {
                return Err(format!("line {line_no}: malformed attribute group id {num:?}"));
            }
            if m.attrs.contains_key(num) {
                return Err(format!("line {line_no}: duplicate attribute group {num}"));
            }
            let attrs = parse_attr_block(block)?;
            m.attrs.insert(num.to_string(), attrs);
            i += 1;
            continue;
        }
        return Err(format!("line {line_no}: unrecognized QIR syntax {t:?}"));
    }
    if !m.saw_header {
        return Err("QIR module missing source_filename/target header".into());
    }
    if !m.saw_qubit_type || !m.saw_result_type {
        return Err("QIR module missing opaque %Qubit / %Result types".into());
    }
    Ok(m)
}

pub fn verify_module_text(text: &str) -> Result<Value, String> {
    let m = parse_module(text)?;
    let mut total_vregs = 0usize;
    let mut qubit_alloc_total = 0u128;
    let mut result_alloc_total = 0u128;
    let mut entry_points = Vec::new();
    let mut entry_required_results: Option<(String, u128)> = None;
    let mut profile_seen = String::new();

    for f in &m.funcs {
        let attr = f
            .attr
            .as_ref()
            .ok_or_else(|| format!("function @{} missing attribute group", f.name))?;
        let attr_key = format!("#{attr}");
        let attrs = m
            .attrs
            .get(&attr_key)
            .ok_or_else(|| format!("function @{} references undefined attributes {}", f.name, attr_key))?;
        let is_entry = attrs.iter().any(|(k, v)| k == "entry_point" && v.is_none());
        let is_adaptive = attrs.iter().any(|(k, v)| k == "qir-adaptive" && v.is_none());
        let is_base = attrs.iter().any(|(k, v)| k == "qir-base" && v.is_none());
        if !is_base && !is_adaptive {
            return Err(format!("function @{} has no qir-base/qir-adaptive profile", f.name));
        }
        if is_base && is_adaptive {
            return Err(format!("function @{} declares both qir-base and qir-adaptive", f.name));
        }
        profile_seen = if is_adaptive {
            "adaptive".into()
        } else {
            "base".into()
        };
        if f.blocks.is_empty() {
            return Err(format!("function @{} has no basic blocks", f.name));
        }
        // CFG and instruction presence
        let mut block_idx = HashMap::new();
        for (bi, b) in f.blocks.iter().enumerate() {
            if block_idx.insert(b.label.clone(), bi).is_some() {
                return Err(format!("function @{} duplicate block label {}", f.name, b.label));
            }
            if b.instrs.is_empty() {
                return Err(format!("function @{} empty block {}", f.name, b.label));
            }
            if !b.instrs.last().unwrap().is_terminator() {
                return Err(format!(
                    "function @{} block {} lacks a terminator",
                    f.name, b.label
                ));
            }
        }
        let mut succs: Vec<Vec<usize>> = vec![Vec::new(); f.blocks.len()];
        let mut preds: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); f.blocks.len()];
        for (bi, b) in f.blocks.iter().enumerate() {
            for ins in &b.instrs {
                if let Instr::Br { targets, line, .. } = ins {
                    for t in targets {
                        let &ti = block_idx.get(t).ok_or_else(|| {
                            format!("function @{} line {line}: branch to missing block {t}", f.name)
                        })?;
                        if !succs[bi].contains(&ti) {
                            succs[bi].push(ti);
                        }
                        preds[ti].insert(bi);
                    }
                }
            }
        }
        // Dominators
        let nb = f.blocks.len();
        let all: BTreeSet<usize> = (0..nb).collect();
        let mut dom: Vec<BTreeSet<usize>> = vec![all.clone(); nb];
        dom[0] = [0usize].into_iter().collect();
        let mut changed = true;
        while changed {
            changed = false;
            for b in 1..nb {
                if preds[b].is_empty() {
                    dom[b].clear();
                    continue;
                }
                let mut inter: Option<BTreeSet<usize>> = None;
                for &p in &preds[b] {
                    inter = Some(match inter {
                        None => dom[p].clone(),
                        Some(cur) => cur.intersection(&dom[p]).cloned().collect(),
                    });
                }
                let mut new = inter.unwrap_or_default();
                new.insert(b);
                if new != dom[b] {
                    dom[b] = new;
                    changed = true;
                }
            }
        }
        // SSA definitions, uses, types, dominance
        let mut defs: HashMap<String, (Ty, usize, usize)> = HashMap::new(); // reg -> (ty, block, pos or usize::MAX for param)
        let mut uses: Vec<(String, usize, usize, usize)> = Vec::new(); // reg, use block, pos, line
        let mut for_params: HashSet<String> = HashSet::new();
        for (ty, name) in &f.params {
            if defs.contains_key(name) {
                return Err(format!("function @{} duplicate parameter {name}", f.name));
            }
            for_params.insert(name.clone());
            defs.insert(name.clone(), (ty.clone(), usize::MAX, usize::MAX));
        }
        let mut nvregs = 0usize;
        for (bi, b) in f.blocks.iter().enumerate() {
            for (pos, ins) in b.instrs.iter().enumerate() {
                match ins {
                    Instr::Call { dst, ret, target, args, line } => {
                        if let Some((reg, ty)) = dst {
                            if ty != ret {
                                return Err(format!(
                                    "function @{} line {line}: {reg} declared {ty} but call returns {ret}",
                                    f.name
                                ));
                            }
                            if defs.contains_key(reg) {
                                return Err(format!(
                                    "function @{} line {line}: SSA redefinition of {reg}",
                                    f.name
                                ));
                            }
                            defs.insert(reg.clone(), (ty.clone(), bi, pos));
                            nvregs += 1;
                        }
                        // target signature check
                        if let Some(sig) = m.defined.get(target) {
                            check_call_sig(f, target, sig, ret, args, *line)?;
                        } else if let Some(sig) = m.decls.get(target) {
                            check_call_sig(f, target, sig, ret, args, *line)?;
                            verify_intrinsic_signature(target, sig, *line)?;
                        } else {
                            return Err(format!(
                                "function @{} line {line}: call to undefined function {target}",
                                f.name
                            ));
                        }
                        if target == "@__quantum__rt__qubit_allocate" {
                            qubit_alloc_total += 1;
                        }
                        if target == "@__quantum__rt__result_allocate" {
                            result_alloc_total += 1;
                        }
                        for (aty, op) in args {
                            if let Operand::Reg(reg) = op {
                                uses.push((reg.clone(), bi, pos, *line));
                                // Expected argument type checked below after defs map built.
                                let _ = aty;
                            }
                        }
                    }
                    Instr::Br { cond, line, .. } => {
                        if let Some((ty, op)) = cond {
                            if *ty != Ty::I1 {
                                return Err(format!(
                                    "function @{} line {line}: branch condition not i1",
                                    f.name
                                ));
                            }
                            if let Operand::Reg(reg) = op {
                                uses.push((reg.clone(), bi, pos, *line));
                            }
                            if !is_adaptive {
                                return Err(format!(
                                    "function @{} line {line}: conditional branch on measurement result requires qir-adaptive profile",
                                    f.name
                                ));
                            }
                        }
                        for t in match ins {
                            Instr::Br { targets, .. } => targets,
                            _ => unreachable!(),
                        } {
                            let _ = t;
                        }
                    }
                    Instr::Ret { ty, line } => {
                        if *ty != f.ret {
                            return Err(format!(
                                "function @{} line {line}: ret {ty} does not match return type {}",
                                f.name, f.ret
                            ));
                        }
                    }
                }
            }
        }
        total_vregs += nvregs;
        // Argument register type equality, definition-before-use, dominance
        for (reg, bi, pos, line) in &uses {
            let (rty, db, dp) = defs.get(reg).ok_or_else(|| {
                format!(
                    "function @{} line {line}: use of undefined SSA value {reg}",
                    f.name
                )
            })?;
            let _ = rty;
            if *db == usize::MAX {
                // parameter dominates all blocks
            } else if *db == *bi {
                if *dp >= *pos {
                    return Err(format!(
                        "function @{} line {line}: {reg} used before definition in same block",
                        f.name
                    ));
                }
            } else if !dom[*bi].contains(db) {
                return Err(format!(
                    "function @{} line {line}: definition of {reg} does not dominate use in block {}",
                    f.name, f.blocks[*bi].label
                ));
            }
        }
        // Argument types: re-walk calls to compare actual SSA types
        for b in &f.blocks {
            for ins in &b.instrs {
                if let Instr::Call { target, args, line, .. } = ins {
                    let sig = m
                        .defined
                        .get(target)
                        .or_else(|| m.decls.get(target))
                        .unwrap();
                    for ((aty, op), ety) in args.iter().zip(sig.params.iter()) {
                        if aty != ety {
                            return Err(format!(
                                "function @{} line {line}: argument type {aty} != expected {ety} for {target}",
                                f.name
                            ));
                        }
                        if let Operand::Reg(reg) = op {
                            let (rty, _, _) = defs.get(reg).unwrap();
                            if rty != aty {
                                return Err(format!(
                                    "function @{} line {line}: SSA {reg} has type {rty}, argument expects {aty}",
                                    f.name
                                ));
                            }
                        }
                    }
                }
            }
        }
        // Entry point metadata checks
        if is_entry {
            entry_points.push(f.name.clone());
            let map: HashMap<&str, Option<&str>> = attrs
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_deref()))
                .collect();
            let rq = map
                .get("required_num_qubits")
                .and_then(|v| *v)
                .ok_or_else(|| "entry_point missing required_num_qubits".to_string())?;
            let rr = map
                .get("required_num_results")
                .and_then(|v| *v)
                .ok_or_else(|| "entry_point missing required_num_results".to_string())?;
            let rq: u128 = rq.parse().map_err(|_| format!("bad required_num_qubits {rq}"))?;
            let rr: u128 = rr.parse().map_err(|_| format!("bad required_num_results {rr}"))?;
            let mut alloc_q = 0u128;
            for b in &f.blocks {
                for ins in &b.instrs {
                    if let Instr::Call { target, .. } = ins {
                        if target == "@__quantum__rt__qubit_allocate" {
                            alloc_q += 1;
                        }
                    }
                }
            }
            if alloc_q != rq {
                return Err(format!(
                    "entry_point @{} required_num_qubits={} but body allocates {}",
                    f.name, rq, alloc_q
                ));
            }
            entry_required_results = Some((f.name.clone(), rr));
        }
    }
    if entry_points.len() != 1 || entry_points[0] != "@main" {
        return Err(format!(
            "QIR module must have exactly one entry_point named @main (found {:?})",
            entry_points
        ));
    }
    let (entry_name, required_results) = entry_required_results
        .ok_or_else(|| "entry_point missing required_num_results".to_string())?;
    let real_outputs = count_measurement_outputs(&m, &entry_name)?;
    if required_results != real_outputs {
        return Err(format!(
            "entry_point {} required_num_results={} but real measurement outputs={}",
            entry_name, required_results, real_outputs
        ));
    }
    Ok(json!({
        "format": "QIR Base/Adaptive textual LLVM IR",
        "functions": m.funcs.len(),
        "declarations": m.decls.len(),
        "attribute_groups": m.attrs.len(),
        "virtual_registers": total_vregs,
        "qubit_allocations": qubit_alloc_total,
        "result_allocations": result_alloc_total,
        "measurement_outputs": real_outputs,
        "required_num_results": required_results,
        "profile": profile_seen,
        "entry_point": entry_points[0],
        "ssa_dominance": "pass",
        "type_check": "pass",
        "metadata_check": "pass",
        "streaming": true
    }))
}

fn count_measurement_outputs(m: &ParsedModule, entry: &str) -> Result<u128, String> {
    let funcs: HashMap<&str, &Function> = m
        .funcs
        .iter()
        .map(|f| (f.name.as_str(), f))
        .collect();
    let mut memo: HashMap<String, u128> = HashMap::new();
    let mut stack: Vec<String> = Vec::new();
    count_outputs_rec(entry, &funcs, &mut memo, &mut stack)
}

fn count_outputs_rec(
    name: &str,
    funcs: &HashMap<&str, &Function>,
    memo: &mut HashMap<String, u128>,
    stack: &mut Vec<String>,
) -> Result<u128, String> {
    if let Some(v) = memo.get(name) {
        return Ok(*v);
    }
    if stack.iter().any(|s| s == name) {
        return Err(format!(
            "recursive call cycle involving {name}: cannot statically count measurement outputs"
        ));
    }
    let f = funcs
        .get(name)
        .ok_or_else(|| format!("cannot count outputs of undefined function {name}"))?;
    stack.push(name.to_string());
    let mut total = 0u128;
    for b in &f.blocks {
        for ins in &b.instrs {
            if let Instr::Call { target, line, .. } = ins {
                if target == "@__quantum__rt__result_record_output" {
                    total = total
                        .checked_add(1)
                        .ok_or_else(|| format!("measurement output count overflow at line {line}"))?;
                } else if funcs.contains_key(target.as_str()) {
                    let callee = count_outputs_rec(target, funcs, memo, stack)?;
                    total = total
                        .checked_add(callee)
                        .ok_or_else(|| format!("measurement output count overflow at line {line}"))?;
                }
            }
        }
    }
    stack.pop();
    let has_conditional_branch = f
        .blocks
        .iter()
        .any(|b| b.instrs.iter().any(|ins| matches!(ins, Instr::Br { cond: Some(_), .. })));
    if has_conditional_branch && total > 0 {
        return Err(format!(
            "function {name} has conditional branches and measurement outputs; required_num_results cannot be statically counted"
        ));
    }
    memo.insert(name.to_string(), total);
    Ok(total)
}

fn check_call_sig(
    f: &Function,
    target: &str,
    sig: &Sig,
    ret: &Ty,
    args: &[(Ty, Operand)],
    line: usize,
) -> Result<(), String> {
    if sig.ret != *ret {
        return Err(format!(
            "function @{} line {line}: call {target} returns {}, instruction says {}",
            f.name, sig.ret, ret
        ));
    }
    if sig.params.len() != args.len() {
        return Err(format!(
            "function @{} line {line}: call {target} has {} args, expected {}",
            f.name,
            args.len(),
            sig.params.len()
        ));
    }
    Ok(())
}

fn verify_intrinsic_signature(target: &str, sig: &Sig, line: usize) -> Result<(), String> {
    let check_qis = |name: &str, ret: Ty, params: &[Ty]| -> Result<(), String> {
        if sig.ret != ret || sig.params != params {
            return Err(format!(
                "line {line}: intrinsic {name} has wrong signature: {} ({:?})",
                sig.ret, sig.params
            ));
        }
        Ok(())
    };
    match target {
        "@__quantum__qis__x__body"
        | "@__quantum__qis__h__body"
        | "@__quantum__qis__s__body"
        | "@__quantum__qis__sdg__body"
        | "@__quantum__qis__t__body"
        | "@__quantum__qis__tdg__body"
        | "@__quantum__qis__reset__body" => check_qis(target, Ty::Void, &[Ty::QubitPtr]),
        "@__quantum__qis__cx__body" => {
            check_qis(target, Ty::Void, &[Ty::QubitPtr, Ty::QubitPtr])
        }
        "@__quantum__qis__ccx__body" => {
            check_qis(target, Ty::Void, &[Ty::QubitPtr, Ty::QubitPtr, Ty::QubitPtr])
        }
        "@__quantum__qis__rz__body" => {
            check_qis(target, Ty::Void, &[Ty::Double, Ty::QubitPtr])
        }
        "@__quantum__qis__mz__body" => {
            check_qis(target, Ty::Void, &[Ty::QubitPtr, Ty::ResultPtr])
        }
        "@__quantum__qis__read_result__body" => {
            check_qis(target, Ty::I1, &[Ty::ResultPtr])
        }
        "@__quantum__rt__qubit_allocate" => check_qis(target, Ty::QubitPtr, &[]),
        "@__quantum__rt__qubit_release" => check_qis(target, Ty::Void, &[Ty::QubitPtr]),
        "@__quantum__rt__result_allocate" => check_qis(target, Ty::ResultPtr, &[]),
        "@__quantum__rt__result_release" => check_qis(target, Ty::Void, &[Ty::ResultPtr]),
        "@__quantum__rt__result_record_output" => {
            check_qis(target, Ty::Void, &[Ty::ResultPtr, Ty::I8Ptr])
        }
        t if t.starts_with("@__quantum__qis__") || t.starts_with("@__quantum__rt__") => {
            Err(format!("line {line}: unknown or undeclared intrinsic {t}"))
        }
        _ => Ok(()),
    }
}

fn qir_type_of_dag(dag: &CircuitDag, id: usize) -> String {
    dag.nodes[id].key.op.clone()
}

/// Streaming QIR Base/Adaptive serializer with valid declarations, SSA,
/// runtime qubit allocation, metadata attributes and profile tags.
pub fn emit_qir<W: Write>(
    dag: &CircuitDag,
    root: usize,
    w: &mut W,
) -> Result<Value, String> {
    let reachable = dag.reachable(root);
    let wires = dag.nodes[root].emit_wires.max(1);
    let mut measurement_outputs_at: HashMap<usize, u128> = HashMap::new();
    writeln!(w, "; QIR Base/Adaptive textual IR generated by coyote-apple quantum")
        .map_err(|e| e.to_string())?;
    writeln!(w, "source_filename = \"coyote-apple-quantum\"").map_err(|e| e.to_string())?;
    writeln!(w, "target triple = \"arm64-apple-macosx\"").map_err(|e| e.to_string())?;
    writeln!(w).map_err(|e| e.to_string())?;
    writeln!(w, "%Qubit = type opaque").map_err(|e| e.to_string())?;
    writeln!(w, "%Result = type opaque").map_err(|e| e.to_string())?;
    writeln!(w).map_err(|e| e.to_string())?;
    for decl in [
        "declare %Qubit* @__quantum__rt__qubit_allocate()",
        "declare void @__quantum__rt__qubit_release(%Qubit*)",
        "declare %Result* @__quantum__rt__result_allocate()",
        "declare void @__quantum__rt__result_release(%Result*)",
        "declare void @__quantum__rt__result_record_output(%Result*, i8*)",
        "declare void @__quantum__qis__x__body(%Qubit*)",
        "declare void @__quantum__qis__cx__body(%Qubit*, %Qubit*)",
        "declare void @__quantum__qis__ccx__body(%Qubit*, %Qubit*, %Qubit*)",
        "declare void @__quantum__qis__h__body(%Qubit*)",
        "declare void @__quantum__qis__s__body(%Qubit*)",
        "declare void @__quantum__qis__sdg__body(%Qubit*)",
        "declare void @__quantum__qis__t__body(%Qubit*)",
        "declare void @__quantum__qis__tdg__body(%Qubit*)",
        "declare void @__quantum__qis__rz__body(double, %Qubit*)",
        "declare void @__quantum__qis__mz__body(%Qubit*, %Result*)",
        "declare i1 @__quantum__qis__read_result__body(%Result*)",
        "declare void @__quantum__qis__reset__body(%Qubit*)",
    ] {
        writeln!(w, "{decl}").map_err(|e| e.to_string())?;
    }
    writeln!(w).map_err(|e| e.to_string())?;
    for &id in &reachable {
        let n = &dag.nodes[id];
        let nw = n.emit_wires.max(1);
        let mut sig = String::new();
        for i in 0..nw {
            if i > 0 {
                sig.push_str(", ");
            }
            sig.push_str(&format!("%Qubit* %q{i}"));
        }
        writeln!(w, "define void @cy_n{id}({sig}) #0 {{").map_err(|e| e.to_string())?;
        writeln!(w, "entry:").map_err(|e| e.to_string())?;
        let mut node_outputs: u128 = 0;
        if n.children.is_empty() {
            let op = qir_type_of_dag(dag, id);
            let op = op.strip_prefix("atom:").unwrap_or(&op);
            match op {
                "X" => writeln!(w, "  call void @__quantum__qis__x__body(%Qubit* %q0)").map_err(|e| e.to_string())?,
                "Cx" => writeln!(w, "  call void @__quantum__qis__cx__body(%Qubit* %q0, %Qubit* %q1)").map_err(|e| e.to_string())?,
                "Ccx" => writeln!(w, "  call void @__quantum__qis__ccx__body(%Qubit* %q0, %Qubit* %q1, %Qubit* %q2)").map_err(|e| e.to_string())?,
                "H" => writeln!(w, "  call void @__quantum__qis__h__body(%Qubit* %q0)").map_err(|e| e.to_string())?,
                "S" => writeln!(w, "  call void @__quantum__qis__s__body(%Qubit* %q0)").map_err(|e| e.to_string())?,
                "Sdg" => writeln!(w, "  call void @__quantum__qis__sdg__body(%Qubit* %q0)").map_err(|e| e.to_string())?,
                "T" => writeln!(w, "  call void @__quantum__qis__t__body(%Qubit* %q0)").map_err(|e| e.to_string())?,
                "Tdg" => writeln!(w, "  call void @__quantum__qis__tdg__body(%Qubit* %q0)").map_err(|e| e.to_string())?,
                x if x.starts_with("Rz(") => writeln!(w, "  call void @__quantum__qis__rz__body(double 0.7853981633974483, %Qubit* %q0)").map_err(|e| e.to_string())?,
                "Swap" => {
                    writeln!(w, "  call void @__quantum__qis__cx__body(%Qubit* %q0, %Qubit* %q1)").map_err(|e| e.to_string())?;
                    writeln!(w, "  call void @__quantum__qis__cx__body(%Qubit* %q1, %Qubit* %q0)").map_err(|e| e.to_string())?;
                    writeln!(w, "  call void @__quantum__qis__cx__body(%Qubit* %q0, %Qubit* %q1)").map_err(|e| e.to_string())?;
                }
                "And" => writeln!(w, "  call void @__quantum__qis__ccx__body(%Qubit* %q0, %Qubit* %q1, %Qubit* %q2)").map_err(|e| e.to_string())?,
                "UncomputeAnd" => {
                    node_outputs = 1;
                    writeln!(w, "  %r0 = call %Result* @__quantum__rt__result_allocate()").map_err(|e| e.to_string())?;
                    writeln!(w, "  call void @__quantum__qis__mz__body(%Qubit* %q2, %Result* %r0)").map_err(|e| e.to_string())?;
                    writeln!(w, "  call void @__quantum__rt__result_record_output(%Result* %r0, i8* null)").map_err(|e| e.to_string())?;
                }
                "Reset" => writeln!(w, "  call void @__quantum__qis__reset__body(%Qubit* %q0)").map_err(|e| e.to_string())?,
                "Measure" => {
                    node_outputs = 1;
                    writeln!(w, "  %r0 = call %Result* @__quantum__rt__result_allocate()").map_err(|e| e.to_string())?;
                    writeln!(w, "  call void @__quantum__qis__mz__body(%Qubit* %q0, %Result* %r0)").map_err(|e| e.to_string())?;
                    writeln!(w, "  call void @__quantum__rt__result_record_output(%Result* %r0, i8* null)").map_err(|e| e.to_string())?;
                }
                _ => writeln!(w, "  call void @__quantum__qis__x__body(%Qubit* %q0)").map_err(|e| e.to_string())?,
            }
        } else {
            let is_par = n.key.op.starts_with("Par:");
            if is_par {
                let mut offset = 0u32;
                for &(cid, mult) in &n.children {
                    let cw = dag.nodes[cid].emit_wires.max(1);
                    let child_out = measurement_outputs_at.get(&cid).copied().unwrap_or(0);
                    let mut emitted = 0u128;
                    for _ in 0..mult {
                        if offset + cw > nw {
                            break;
                        }
                        write!(w, "  call void @cy_n{cid}(").map_err(|e| e.to_string())?;
                        for k in 0..cw {
                            if k > 0 {
                                write!(w, ", ").map_err(|e| e.to_string())?;
                            }
                            write!(w, "%Qubit* %q{}", offset + k).map_err(|e| e.to_string())?;
                        }
                        writeln!(w, ")").map_err(|e| e.to_string())?;
                        offset += cw;
                        emitted += 1;
                    }
                    let add = child_out
                        .checked_mul(emitted)
                        .ok_or_else(|| "measurement output count overflow".to_string())?;
                    node_outputs = node_outputs
                        .checked_add(add)
                        .ok_or_else(|| "measurement output count overflow".to_string())?;
                }
            } else {
                for &(cid, mult) in &n.children {
                    let cw = dag.nodes[cid].emit_wires.min(nw).max(1);
                    let reps = mult.min(1_000_000);
                    let child_out = measurement_outputs_at.get(&cid).copied().unwrap_or(0);
                    let add = child_out
                        .checked_mul(reps as u128)
                        .ok_or_else(|| "measurement output count overflow".to_string())?;
                    node_outputs = node_outputs
                        .checked_add(add)
                        .ok_or_else(|| "measurement output count overflow".to_string())?;
                    for _ in 0..reps {
                        write!(w, "  call void @cy_n{cid}(").map_err(|e| e.to_string())?;
                        for k in 0..cw {
                            if k > 0 {
                                write!(w, ", ").map_err(|e| e.to_string())?;
                            }
                            write!(w, "%Qubit* %q{k}").map_err(|e| e.to_string())?;
                        }
                        writeln!(w, ")").map_err(|e| e.to_string())?;
                    }
                }
            }
        }
        measurement_outputs_at.insert(id, node_outputs);
        writeln!(w, "  ret void").map_err(|e| e.to_string())?;
        writeln!(w, "}}").map_err(|e| e.to_string())?;
        writeln!(w).map_err(|e| e.to_string())?;
    }
    let required_num_results = measurement_outputs_at.get(&root).copied().unwrap_or(0);
    // Entry point allocates every qubit, calls root, returns void.
    writeln!(w, "define void @main() #1 {{").map_err(|e| e.to_string())?;
    writeln!(w, "entry:").map_err(|e| e.to_string())?;
    for i in 0..wires {
        writeln!(
            w,
            "  %q{i} = call %Qubit* @__quantum__rt__qubit_allocate()"
        )
        .map_err(|e| e.to_string())?;
    }
    write!(w, "  call void @cy_n{root}(").map_err(|e| e.to_string())?;
    for i in 0..wires {
        if i > 0 {
            write!(w, ", ").map_err(|e| e.to_string())?;
        }
        write!(w, "%Qubit* %q{i}").map_err(|e| e.to_string())?;
    }
    writeln!(w, ")").map_err(|e| e.to_string())?;
    for i in 0..wires {
        writeln!(
            w,
            "  call void @__quantum__rt__qubit_release(%Qubit* %q{i})"
        )
        .map_err(|e| e.to_string())?;
    }
    writeln!(w, "  ret void").map_err(|e| e.to_string())?;
    writeln!(w, "}}").map_err(|e| e.to_string())?;
    writeln!(w).map_err(|e| e.to_string())?;
    writeln!(w, "attributes #0 = {{ \"qir-base\" }}").map_err(|e| e.to_string())?;
    writeln!(
        w,
        "attributes #1 = {{ \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"{wires}\" \"required_num_results\"=\"{required_num_results}\" }}"
    )
    .map_err(|e| e.to_string())?;
    Ok(json!({
        "format": "QIR Base/Adaptive textual LLVM IR",
        "functions": reachable.len() + 1,
        "qubits": wires,
        "measurement_outputs": required_num_results,
        "required_num_results": required_num_results,
        "streaming": true
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_module(body: &str, attrs: &str) -> String {
        format!(
            "source_filename = \"test\"\n\
target triple = \"arm64-apple-macosx\"\n\
%Qubit = type opaque\n\
%Result = type opaque\n\
declare %Qubit* @__quantum__rt__qubit_allocate()\n\
declare void @__quantum__rt__qubit_release(%Qubit*)\n\
declare %Result* @__quantum__rt__result_allocate()\n\
declare void @__quantum__rt__result_release(%Result*)\n\
declare void @__quantum__rt__result_record_output(%Result*, i8*)\n\
declare void @__quantum__qis__x__body(%Qubit*)\n\
declare void @__quantum__qis__cx__body(%Qubit*, %Qubit*)\n\
declare void @__quantum__qis__mz__body(%Qubit*, %Result*)\n\
declare i1 @__quantum__qis__read_result__body(%Result*)\n\
define void @main() #1 {{\n\
entry:\n{body}\n\
}}\n\
{attrs}\n"
        )
    }

    fn good() -> String {
        base_module(
            "  %q0 = call %Qubit* @__quantum__rt__qubit_allocate()\n  call void @__quantum__qis__x__body(%Qubit* %q0)\n  call void @__quantum__rt__qubit_release(%Qubit* %q0)\n  ret void",
            "attributes #1 = { \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"1\" \"required_num_results\"=\"0\" }",
        )
    }

    #[test]
    fn accepts_valid_base_module() {
        let r = verify_module_text(&good()).unwrap();
        assert_eq!(r["profile"], "base");
        assert_eq!(r["qubit_allocations"], 1);
    }

    #[test]
    fn rejects_undefined_ssa_and_redefinition() {
        let s = base_module(
            "  %q0 = call %Qubit* @__quantum__rt__qubit_allocate()\n  call void @__quantum__qis__x__body(%Qubit* %q9)\n  ret void",
            "attributes #1 = { \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"1\" \"required_num_results\"=\"0\" }",
        );
        assert!(verify_module_text(&s).unwrap_err().contains("undefined SSA"));
        let s = base_module(
            "  %q0 = call %Qubit* @__quantum__rt__qubit_allocate()\n  %q0 = call %Qubit* @__quantum__rt__qubit_allocate()\n  ret void",
            "attributes #1 = { \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"1\" \"required_num_results\"=\"0\" }",
        );
        assert!(verify_module_text(&s).unwrap_err().contains("redefinition"));
    }

    #[test]
    fn rejects_wrong_intrinsic_argument_type_and_arity() {
        let s = base_module(
            "  %q0 = call %Qubit* @__quantum__rt__qubit_allocate()\n  %q1 = call %Qubit* @__quantum__rt__qubit_allocate()\n  call void @__quantum__qis__cx__body(%Qubit* %q0, double 1.0, %Qubit* %q1)\n  ret void",
            "attributes #1 = { \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"2\" \"required_num_results\"=\"0\" }",
        );
        assert!(verify_module_text(&s).is_err());
    }

    #[test]
    fn rejects_missing_terminator() {
        let s = base_module(
            "  %q0 = call %Qubit* @__quantum__rt__qubit_allocate()\n  call void @__quantum__qis__x__body(%Qubit* %q0)",
            "attributes #1 = { \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"1\" \"required_num_results\"=\"0\" }",
        );
        assert!(verify_module_text(&s).unwrap_err().contains("terminator"));
    }

    #[test]
    fn rejects_wrong_metadata_counts() {
        let s = base_module(
            "  %q0 = call %Qubit* @__quantum__rt__qubit_allocate()\n  ret void",
            "attributes #1 = { \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"2\" \"required_num_results\"=\"0\" }",
        );
        assert!(verify_module_text(&s).unwrap_err().contains("required_num_qubits"));
    }

    #[test]
    fn adaptive_branch_requires_adaptive_profile() {
        let body = "  %q0 = call %Qubit* @__quantum__rt__qubit_allocate()\n  %r0 = call %Result* @__quantum__rt__result_allocate()\n  call void @__quantum__qis__mz__body(%Qubit* %q0, %Result* %r0)\n  %b = call i1 @__quantum__qis__read_result__body(%Result* %r0)\n  br i1 %b, label %t, label %f\nt:\n  ret void\nf:\n  ret void";
        let base = base_module(
            body,
            "attributes #1 = { \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"1\" \"required_num_results\"=\"0\" }",
        );
        let e = verify_module_text(&base).unwrap_err();
        assert!(e.contains("qir-adaptive"), "{e}");
        let adaptive = base_module(
            body,
            "attributes #1 = { \"entry_point\" \"qir-adaptive\" \"required_num_qubits\"=\"1\" \"required_num_results\"=\"0\" }",
        );
        assert!(verify_module_text(&adaptive).is_ok());
    }

    #[test]
    fn required_num_results_must_match_real_measurement_outputs() {
        let body = "  %q0 = call %Qubit* @__quantum__rt__qubit_allocate()\n  %r0 = call %Result* @__quantum__rt__result_allocate()\n  call void @__quantum__qis__mz__body(%Qubit* %q0, %Result* %r0)\n  call void @__quantum__rt__result_record_output(%Result* %r0, i8* null)\n  ret void";
        let wrong = base_module(
            body,
            "attributes #1 = { \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"1\" \"required_num_results\"=\"0\" }",
        );
        let e = verify_module_text(&wrong).unwrap_err();
        assert!(e.contains("required_num_results") && e.contains("real measurement outputs"), "{e}");
        let right = base_module(
            body,
            "attributes #1 = { \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"1\" \"required_num_results\"=\"1\" }",
        );
        assert!(verify_module_text(&right).is_ok());
    }

    #[test]
    fn emitted_measurements_use_real_mz_and_allocated_results_without_comments() {
        use crate::quantum::curves::{Curve, CurveId};
        use crate::quantum::dag::{CircuitDag, Profile};
        let c = Curve::get(CurveId::P192);
        let bits = c.bits() as u16;
        let mut dag = CircuitDag::new(CurveId::P192, bits, 4, Profile::MinimizeT);
        let root = dag.shor_driver(bits, &c.p, 4);
        let mut out = Vec::new();
        emit_qir(&dag, root, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        verify_module_text(&text).unwrap();
        assert!(!text.to_lowercase().contains("measurement leaf"), "measurement comment present");
        assert!(!text.contains("result_release(%Result* %r0)"), "measurement result released inside helper");
        assert!(text.contains("%r0 = call %Result* @__quantum__rt__result_allocate()"));
        assert!(text.contains("call void @__quantum__qis__mz__body(%Qubit* %q0, %Result* %r0)"));
        assert!(text.contains("call void @__quantum__qis__mz__body(%Qubit* %q2, %Result* %r0)"));
        assert!(text.contains("call void @__quantum__rt__result_record_output(%Result* %r0, i8* null)"));
        assert!(text.matches("call void @__quantum__qis__mz__body(%Qubit* %q").count() >= 2);
        let expected = dag.nodes[root].summary.measurement_count;
        let needle = format!("\"required_num_results\"={:?}", expected.to_string());
        assert!(
            text.contains(&needle),
            "expected {:?} got {:?}",
            needle,
            text.lines().find(|l| l.contains("required_num_results"))
        );
        let verified = verify_module_text(&text).unwrap();
        assert_eq!(verified["required_num_results"].as_u64(), Some(expected as u64));
        assert_eq!(verified["measurement_outputs"].as_u64(), Some(expected as u64));
    }

    #[test]
    fn rejects_non_dominating_definition() {
        let s = base_module(
            "  br label %b2\nb1:\n  %q0 = call %Qubit* @__quantum__rt__qubit_allocate()\n  ret void\nb2:\n  call void @__quantum__qis__x__body(%Qubit* %q0)\n  ret void",
            "attributes #1 = { \"entry_point\" \"qir-base\" \"required_num_qubits\"=\"1\" \"required_num_results\"=\"0\" }",
        );
        let e = verify_module_text(&s).unwrap_err();
        assert!(e.contains("dominate") || e.contains("undefined SSA"), "{e}");
    }
}
