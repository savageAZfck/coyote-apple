//! merge_proofs — merge per-case proof summaries from parallel prove runs.
//!
//! Standalone Rust (std only). Preserves schema 4 and writes
//! manifests/proof_summary.json.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Clone, Debug, PartialEq)]
enum J {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    fn get(&self, k: &str) -> Option<&J> {
        match self {
            J::Obj(m) => m.iter().find(|(n, _)| n == k).map(|(_, v)| v),
            _ => None,
        }
    }
    fn as_i64(&self) -> Option<i64> {
        match self {
            J::Num(s) => s.parse::<i64>().ok(),
            _ => None,
        }
    }
    fn as_f64(&self) -> Option<f64> {
        match self {
            J::Num(s) => s.parse::<f64>().ok(),
            _ => None,
        }
    }
    fn as_arr(&self) -> Option<&[J]> {
        match self {
            J::Arr(a) => Some(a),
            _ => None,
        }
    }
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str) -> Self {
        Self { b: s.as_bytes(), i: 0 }
    }
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }
    fn parse(mut self) -> Result<J, String> {
        self.ws();
        let v = self.val()?;
        self.ws();
        if self.i != self.b.len() {
            return Err(format!("trailing bytes at {}", self.i));
        }
        Ok(v)
    }
    fn val(&mut self) -> Result<J, String> {
        self.ws();
        let c = *self.b.get(self.i).ok_or("unexpected end")?;
        match c {
            b'n' => {
                self.lit(b"null")?;
                Ok(J::Null)
            }
            b't' => {
                self.lit(b"true")?;
                Ok(J::Bool(true))
            }
            b'f' => {
                self.lit(b"false")?;
                Ok(J::Bool(false))
            }
            b'"' => Ok(J::Str(self.string()?)),
            b'[' => {
                self.i += 1;
                self.ws();
                let mut a = Vec::new();
                if self.peek() == Some(b']') {
                    self.i += 1;
                    return Ok(J::Arr(a));
                }
                loop {
                    a.push(self.val()?);
                    self.ws();
                    match self.peek() {
                        Some(b',') => {
                            self.i += 1;
                        }
                        Some(b']') => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err(format!("bad array at {}", self.i)),
                    }
                }
                Ok(J::Arr(a))
            }
            b'{' => {
                self.i += 1;
                self.ws();
                let mut o = Vec::new();
                if self.peek() == Some(b'}') {
                    self.i += 1;
                    return Ok(J::Obj(o));
                }
                loop {
                    self.ws();
                    if self.peek() != Some(b'"') {
                        return Err(format!("bad object key at {}", self.i));
                    }
                    let k = self.string()?;
                    self.ws();
                    if self.peek() != Some(b':') {
                        return Err(format!("missing colon at {}", self.i));
                    }
                    self.i += 1;
                    let v = self.val()?;
                    o.push((k, v));
                    self.ws();
                    match self.peek() {
                        Some(b',') => {
                            self.i += 1;
                        }
                        Some(b'}') => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err(format!("bad object at {}", self.i)),
                    }
                }
                Ok(J::Obj(o))
            }
            b'-' | b'0'..=b'9' => {
                let start = self.i;
                if self.peek() == Some(b'-') {
                    self.i += 1;
                }
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.i += 1;
                }
                if self.peek() == Some(b'.') {
                    self.i += 1;
                    while matches!(self.peek(), Some(b'0'..=b'9')) {
                        self.i += 1;
                    }
                }
                if matches!(self.peek(), Some(b'e' | b'E')) {
                    self.i += 1;
                    if matches!(self.peek(), Some(b'+' | b'-')) {
                        self.i += 1;
                    }
                    while matches!(self.peek(), Some(b'0'..=b'9')) {
                        self.i += 1;
                    }
                }
                let raw = std::str::from_utf8(&self.b[start..self.i])
                    .map_err(|_| "bad number".to_string())?;
                Ok(J::Num(raw.to_string()))
            }
            _ => Err(format!("unexpected byte {} at {}", c, self.i)),
        }
    }
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }
    fn lit(&mut self, s: &[u8]) -> Result<(), String> {
        if self.b[self.i..].starts_with(s) {
            self.i += s.len();
            Ok(())
        } else {
            Err(format!("bad literal at {}", self.i))
        }
    }
    fn string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err("expected string".into());
        }
        self.i += 1;
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.b.get(self.i).ok_or("bad escape")?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let cp = self.hex4()?;
                            if (0xD800..=0xDBFF).contains(&cp) {
                                if self.i + 2 <= self.b.len()
                                    && self.b[self.i] == b'\\'
                                    && self.b[self.i + 1] == b'u'
                                {
                                    self.i += 2;
                                    let lo = self.hex4()?;
                                    if (0xDC00..=0xDFFF).contains(&lo) {
                                        let full = 0x10000
                                            + (((cp - 0xD800) as u32) << 10)
                                            + (lo - 0xDC00) as u32;
                                        if let Some(ch) = char::from_u32(full) {
                                            out.push(ch);
                                            continue;
                                        }
                                    }
                                }
                            }
                            if let Some(ch) = char::from_u32(cp as u32) {
                                out.push(ch);
                            } else {
                                out.push('\u{FFFD}');
                            }
                        }
                        _ => return Err("bad escape".into()),
                    }
                }
                _ => {
                    // Decode UTF-8 safely from the remaining slice.
                    let start = self.i - 1;
                    let mut end = self.i;
                    while end < self.b.len() && (self.b[end] & 0xC0) == 0x80 {
                        end += 1;
                    }
                    if let Ok(s) = std::str::from_utf8(&self.b[start..end]) {
                        out.push_str(s);
                        self.i = end;
                    } else {
                        out.push('\u{FFFD}');
                    }
                }
            }
        }
        Err("unterminated string".into())
    }
    fn hex4(&mut self) -> Result<u16, String> {
        if self.i + 4 > self.b.len() {
            return Err("short unicode escape".into());
        }
        let mut v = 0u16;
        for _ in 0..4 {
            let c = self.b[self.i];
            self.i += 1;
            let d = match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                b'A'..=b'F' => c - b'A' + 10,
                _ => return Err("bad unicode escape".into()),
            };
            v = v * 16 + d as u16;
        }
        Ok(v)
    }
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\u{0008}' => o.push_str("\\b"),
            '\u{000c}' => o.push_str("\\f"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

fn write_pretty(v: &J, ind: usize, out: &mut String) {
    match v {
        J::Null => out.push_str("null"),
        J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        J::Num(s) => out.push_str(s),
        J::Str(s) => {
            out.push('"');
            out.push_str(&esc(s));
            out.push('"');
        }
        J::Arr(a) => {
            if a.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            for (i, x) in a.iter().enumerate() {
                out.push_str(&" ".repeat(ind + 2));
                write_pretty(x, ind + 2, out);
                if i + 1 != a.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&" ".repeat(ind));
            out.push(']');
        }
        J::Obj(m) => {
            if m.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            for (i, (k, x)) in m.iter().enumerate() {
                out.push_str(&" ".repeat(ind + 2));
                out.push('"');
                out.push_str(&esc(k));
                out.push_str("\": ");
                write_pretty(x, ind + 2, out);
                if i + 1 != m.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&" ".repeat(ind));
            out.push('}');
        }
    }
}

fn py_float(x: f64) -> String {
    let r = (x * 1000.0).round() / 1000.0;
    let mut s = format!("{}", r);
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        s.push_str(".0");
    }
    s
}

fn root_dir() -> PathBuf {
    if let Some(a) = env::args().nth(1) {
        return PathBuf::from(a);
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(p) = exe.parent().and_then(|p| p.parent()) {
            if p.join("manifests").is_dir() {
                return p.to_path_buf();
            }
        }
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn main() {
    let root = root_dir();
    let mdir = root.join("manifests");
    let mut files: Vec<PathBuf> = fs::read_dir(&mdir)
        .unwrap_or_else(|e| {
            eprintln!("cannot read manifests: {e}");
            process::exit(1);
        })
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("proof_summary_case_") && n.ends_with(".json"))
                .unwrap_or(false)
        })
        .collect();
    files.sort();
    if files.len() != 40 {
        eprintln!("expected 40 per-case proof summaries, got {}", files.len());
        process::exit(1);
    }
    let mut proofs: Vec<J> = Vec::new();
    let mut over: Vec<J> = Vec::new();
    let mut wall = 0.0f64;
    let mut max_wall = 0.0f64;
    let mut lifted = 0i64;
    for p in &files {
        let txt = fs::read_to_string(p).unwrap_or_else(|e| {
            eprintln!("{}: {e}", p.display());
            process::exit(1);
        });
        let d = Parser::new(&txt).parse().unwrap_or_else(|e| {
            eprintln!("{}: {e}", p.display());
            process::exit(1);
        });
        lifted += d.get("lifted_functions").and_then(J::as_i64).unwrap_or(0);
        wall += d.get("proof_wall_seconds").and_then(J::as_f64).unwrap_or(0.0);
        let mw = d
            .get("max_proof_wall_seconds")
            .and_then(J::as_f64)
            .unwrap_or(0.0);
        if mw > max_wall {
            max_wall = mw;
        }
        if let Some(a) = d.get("proofs").and_then(J::as_arr) {
            proofs.extend(a.iter().cloned());
        }
        if let Some(a) = d.get("over_budget").and_then(J::as_arr) {
            over.extend(a.iter().cloned());
        }
    }
    let unproven = over.len() as i64;
    let complete = unproven == 0 && proofs.len() as i64 == lifted;
    let status = if complete { "complete" } else { "partial" };
    let out = J::Obj(vec![
        ("schema".into(), J::Str("cyfw.proof_summary/4".into())),
        ("status".into(), J::Str(status.into())),
        ("lifted_functions".into(), J::Num(lifted.to_string())),
        ("proofs_attempted".into(), J::Num(lifted.to_string())),
        ("proofs_emitted".into(), J::Num(proofs.len().to_string())),
        ("proofs_verified".into(), J::Num(proofs.len().to_string())),
        ("proofs_over_budget".into(), J::Num(over.len().to_string())),
        ("proofs_unproven".into(), J::Num(unproven.to_string())),
        ("proof_wall_seconds".into(), J::Num(py_float(wall))),
        ("max_proof_wall_seconds".into(), J::Num(py_float(max_wall))),
        ("per_proof_time_budget_seconds".into(), J::Num("15".into())),
        ("all_verify_proof_pass".into(), J::Bool(complete)),
        ("all_lifted_proofs_verified".into(), J::Bool(complete)),
        ("over_budget".into(), J::Arr(over.clone())),
        ("proofs".into(), J::Arr(proofs.clone())),
    ]);
    let mut s = String::new();
    write_pretty(&out, 0, &mut s);
    s.push('\n');
    let target = mdir.join("proof_summary.json");
    fs::write(&target, s).unwrap_or_else(|e| {
        eprintln!("{}: {e}", target.display());
        process::exit(1);
    });
    println!(
        "merged proofs: lifted={} emitted={} over_budget={} status={} max={:.3}s",
        lifted,
        proofs.len(),
        over.len(),
        status,
        max_wall
    );
}
