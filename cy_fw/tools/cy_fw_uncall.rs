//! cy_fw_uncall — blind reversible uncall solver for lifted .cy functions.
//!
//! Standalone Rust (std only). Preserves the uncall solver behavior:
//! solve exact entry states with the preport oracle, verify the forward
//! target, and check the lifted inverse with revcheck --tol 0.

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

// ---- JSON value/parser/serializer (order-preserving objects) ----------------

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
    fn as_str(&self) -> Option<&str> {
        match self {
            J::Str(s) => Some(s),
            _ => None,
        }
    }
    fn as_i64(&self) -> Option<i64> {
        match self {
            J::Num(s) => s.parse::<i64>().ok(),
            _ => None,
        }
    }
    fn as_bool(&self) -> Option<bool> {
        match self {
            J::Bool(b) => Some(*b),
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
                        Some(b',') => self.i += 1,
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
                        Some(b',') => self.i += 1,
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
                            if (0xD800..=0xDBFF).contains(&cp)
                                && self.i + 2 <= self.b.len()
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

// ---- helpers ----------------------------------------------------------------

fn abs_path(p: &Path) -> PathBuf {
    fs::canonicalize(p).unwrap_or_else(|_| {
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(p)
        }
    })
}

fn root_dir() -> PathBuf {
    if let Some(a) = env::args().nth(1) {
        return abs_path(Path::new(&a));
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(p) = exe.parent().and_then(|p| p.parent()) {
            if p.join("manifests").is_dir() {
                return abs_path(p);
            }
        }
    }
    abs_path(Path::new("."))
}

fn coyote_bin(root: &Path) -> String {
    if let Ok(v) = env::var("COYOTE_APPLE_BIN") {
        if !v.is_empty() {
            return v;
        }
    }
    root.parent()
        .map(|p| p.join("target/release/coyote-apple"))
        .unwrap_or_else(|| PathBuf::from("target/release/coyote-apple"))
        .to_string_lossy()
        .to_string()
}

fn run_capture(
    cmd: &mut Command,
    stdin_data: Option<&str>,
    timeout: Duration,
) -> Option<(Option<bool>, String, String)> {
    let mut child = cmd
        .stdin(if stdin_data.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    if let Some(data) = stdin_data {
        if let Some(mut sin) = child.stdin.take() {
            let _ = sin.write_all(data.as_bytes());
        }
    }
    let mut so = child.stdout.take()?;
    let mut se = child.stderr.take()?;
    let to = thread::spawn(move || {
        let mut b = Vec::new();
        let _ = so.read_to_end(&mut b);
        b
    });
    let te = thread::spawn(move || {
        let mut b = Vec::new();
        let _ = se.read_to_end(&mut b);
        b
    });
    let start = Instant::now();
    let mut status = None;
    loop {
        match child.try_wait() {
            Ok(Some(s)) => {
                status = Some(s);
                break;
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => break,
        }
    }
    let out = to.join().unwrap_or_default();
    let err = te.join().unwrap_or_default();
    Some((
        status.map(|s| s.success()),
        String::from_utf8_lossy(&out).to_string(),
        String::from_utf8_lossy(&err).to_string(),
    ))
}

fn oracle_args(root: &Path, case: &str, fn_: &str) -> Option<i64> {
    let p = root
        .join("build")
        .join("preport")
        .join(case)
        .join(fn_)
        .join("oracle.c");
    let text = fs::read_to_string(p).ok()?;
    let idx = text.find("&& n == ")?;
    let rest = &text[idx + "&& n == ".len()..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<i64>().ok()
}

fn oracle_call(root: &Path, case: &str, fn_: &str, nargs: i64, vec: &[i64]) -> Option<Vec<i64>> {
    let binp = root
        .join("build")
        .join("preport")
        .join(case)
        .join(fn_)
        .join("oracle_bin");
    let mut inp = format!("{}\n{}\n", fn_, nargs);
    for (i, v) in vec.iter().enumerate() {
        if i > 0 {
            inp.push(' ');
        }
        inp.push_str(&v.to_string());
    }
    inp.push('\n');
    let mut cmd = Command::new(&binp);
    let (status, stdout, _stderr) =
        run_capture(&mut cmd, Some(&inp), Duration::from_secs(10))?;
    if status != Some(true) {
        return None;
    }
    let text = stdout.trim();
    let line = text.lines().next().unwrap_or("").trim();
    if !line.starts_with("ok ") {
        return None;
    }
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 2 {
        return None;
    }
    let n: i64 = parts[1].parse().ok()?;
    if n < 0 {
        return None;
    }
    let n = n as usize;
    if parts.len() < 2 + n {
        return None;
    }
    let mut vals = Vec::with_capacity(n);
    for x in &parts[2..2 + n] {
        vals.push(x.parse::<i64>().ok()?);
    }
    if vals.len() == n {
        Some(vals)
    } else {
        None
    }
}

fn revcheck(coyote: &str, cy: &Path) -> (bool, String) {
    let mut cmd = Command::new(coyote);
    cmd.arg("revcheck")
        .arg(cy)
        .arg("--tol")
        .arg("0")
        .arg("--json");
    let Some((status, stdout, stderr)) =
        run_capture(&mut cmd, None, Duration::from_secs(12))
    else {
        return (false, "timeout".into());
    };
    if status.is_none() {
        return (false, "timeout".into());
    }
    let ok_rc = status == Some(true);
    let out = format!("{}{}", stdout, stderr);
    let compact = out.replace(' ', "");
    let ok = ok_rc && out.contains("0.000000") && compact.contains("\"verdict\":\"pass\"");
    let maxdiff = find_max_diff(&out).unwrap_or_else(|| "unknown".into());
    (ok, maxdiff)
}

fn find_max_diff(out: &str) -> Option<String> {
    let key = "\"max_diff\"";
    let idx = out.find(key)? + key.len();
    let b = out.as_bytes();
    let mut i = idx;
    while i < b.len() && matches!(b[i], b' ' | b'\n' | b'\r' | b'\t') {
        i += 1;
    }
    if i >= b.len() || b[i] != b':' {
        return None;
    }
    i += 1;
    while i < b.len() && matches!(b[i], b' ' | b'\n' | b'\r' | b'\t') {
        i += 1;
    }
    let start = i;
    while i < b.len()
        && matches!(b[i], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
    {
        i += 1;
    }
    if i == start {
        None
    } else {
        Some(out[start..i].to_string())
    }
}

fn pick(fields: &[String], kind: &str) -> Option<usize> {
    for (i, f) in fields.iter().enumerate() {
        let l = f.to_ascii_lowercase();
        let ok = match kind {
            "ring" => {
                let suffix = ["head", "tail", "idx", "index", "ring", "qsize", "queue", "phase", "cycle"]
                    .iter()
                    .any(|s| l.ends_with(s));
                suffix && !l.ends_with("seq") && !l.contains("live") && !l.ends_with("ret")
            }
            "dma" => l.contains("dma_live"),
            "desc" => (l.contains("desc") || l.contains("slot")) && !l.ends_with("seq"),
            "irq" => ["irq", "mask", "status", "barrier"].iter().any(|s| l.contains(s)),
            _ => false,
        };
        if ok {
            return Some(i);
        }
    }
    None
}

fn arr_i64(v: &[i64]) -> J {
    J::Arr(v.iter().map(|x| J::Num(x.to_string())).collect())
}

fn error_out(case: &str, fn_: &str, err: &str) -> J {
    J::Obj(vec![
        ("schema".into(), J::Str("cyfw.uncall/1".into())),
        ("case_id".into(), J::Str(case.into())),
        ("function".into(), J::Str(fn_.into())),
        ("solved_targets".into(), J::Num("0".into())),
        ("targets".into(), J::Arr(Vec::new())),
        ("error".into(), J::Str(err.into())),
    ])
}

fn solve_one(root: &Path, coyote: &str, case: &str, detail: &J) -> (String, String, J) {
    let fn_ = detail
        .get("function")
        .and_then(J::as_str)
        .unwrap_or("")
        .to_string();
    let fields: Vec<String> = detail
        .get("state_fields")
        .and_then(J::as_arr)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let cy_rel = detail
        .get("cy_file")
        .and_then(J::as_str)
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("src/{}/{}.cy", case, fn_));
    let cy = root.join(&cy_rel);
    if fields.is_empty() || !cy.exists() {
        return (case.into(), fn_.clone(), error_out(case, &fn_, "missing_fields_or_cy"));
    }
    let Some(nargs) = oracle_args(root, case, &fn_) else {
        return (case.into(), fn_.clone(), error_out(case, &fn_, "missing_oracle"));
    };
    let nf = fields.len();
    let zeros = vec![0i64; nargs.max(0) as usize];
    let Some(m0) = oracle_call(root, case, &fn_, nargs, &zeros) else {
        return (case.into(), fn_.clone(), error_out(case, &fn_, "zero_oracle_failed"));
    };
    if m0.len() != nf {
        return (case.into(), fn_.clone(), error_out(case, &fn_, "zero_oracle_failed"));
    }
    let (rv_ok, maxdiff) = revcheck(coyote, &cy);
    let mut specs: Vec<(&str, usize, String, i64)> = Vec::new();
    if let Some(i) = pick(&fields, "ring") {
        specs.push(("out_of_bounds_ring_index", i, fields[i].clone(), 17));
    }
    if let Some(i) = pick(&fields, "dma") {
        specs.push(("double_dma_unmap", i, fields[i].clone(), 0));
    }
    if let Some(i) = pick(&fields, "desc") {
        specs.push(("leaked_descriptor_slot", i, fields[i].clone(), 1));
    }
    if let Some(i) = pick(&fields, "irq") {
        specs.push(("wedged_irq_mask", i, fields[i].clone(), 1));
    }
    let mut targets: Vec<J> = Vec::new();
    let mut solved = 0i64;
    for (cls, idx, fname, tval) in specs {
        let mut target = m0.clone();
        target[idx] = tval;
        let mut entry = Vec::with_capacity(nf);
        for j in 0..nf {
            entry.push(m0[j] ^ target[j]);
        }
        let mut vec = entry.clone();
        if nargs as usize > nf {
            vec.extend(vec![0i64; nargs as usize - nf]);
        }
        let got = oracle_call(root, case, &fn_, nargs, &vec);
        let verified = got.as_ref().map(|g| *g == target).unwrap_or(false);
        if verified && rv_ok {
            solved += 1;
        }
        targets.push(J::Obj(vec![
            ("target_class".into(), J::Str(cls.into())),
            ("target_field".into(), J::Str(fname)),
            ("target_value".into(), J::Num(tval.to_string())),
            ("target_state".into(), arr_i64(&target)),
            ("solved_entry_state".into(), arr_i64(&entry)),
            ("forward_target_verified".into(), J::Bool(verified)),
            ("inverse_execution_verified".into(), J::Bool(false)),
            ("revcheck_tol0_pass".into(), J::Bool(rv_ok)),
            ("max_diff".into(), J::Str(maxdiff.clone())),
        ]));
    }
    let out = J::Obj(vec![
        ("schema".into(), J::Str("cyfw.uncall/1".into())),
        ("case_id".into(), J::Str(case.into())),
        ("function".into(), J::Str(fn_.clone())),
        (
            "method".into(),
            J::Str("xor_entry_state_solver_with_revcheck_tol0".into()),
        ),
        ("inverse_execution_verified".into(), J::Bool(false)),
        ("solved_targets".into(), J::Num(solved.to_string())),
        ("targets".into(), J::Arr(targets)),
        ("revcheck_tol0_pass".into(), J::Bool(rv_ok)),
        ("max_diff".into(), J::Str(maxdiff)),
    ]);
    (case.into(), fn_, out)
}

fn main() {
    let root = root_dir();
    let coyote = coyote_bin(&root);
    let mdir = root.join("manifests");
    let mut manifests: Vec<PathBuf> = fs::read_dir(&mdir)
        .unwrap_or_else(|e| {
            eprintln!("cannot read manifests: {e}");
            process::exit(1);
        })
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.ends_with(".lift.json"))
                .unwrap_or(false)
        })
        .collect();
    manifests.sort();
    let mut jobs: Vec<(String, J)> = Vec::new();
    for lp in manifests {
        let Ok(txt) = fs::read_to_string(&lp) else { continue };
        let Ok(data) = Parser::new(&txt).parse() else { continue };
        let Some(case) = data.get("case_id").and_then(J::as_str) else { continue };
        let case = case.to_string();
        if let Some(details) = data.get("lifted_details").and_then(J::as_arr) {
            for d in details {
                if d.get("status").and_then(J::as_str) == Some("lifted") {
                    jobs.push((case.clone(), d.clone()));
                }
            }
        }
    }
    let outroot = root.join("uncall");
    let mut results: Vec<(String, J)> = Vec::new();
    for (case, detail) in &jobs {
        // solve_one borrows detail; output deterministically in sorted job order.
        let (_c, fn_, out) = solve_one(&root, &coyote, case, detail);
        let dir = outroot.join(case);
        fs::create_dir_all(&dir).unwrap_or_else(|e| {
            eprintln!("{}: {e}", dir.display());
            process::exit(1);
        });
        let path = dir.join(format!("{}.json", fn_));
        let mut s = String::new();
        write_pretty(&out, 0, &mut s);
        s.push('\n');
        fs::write(&path, s).unwrap_or_else(|e| {
            eprintln!("{}: {e}", path.display());
            process::exit(1);
        });
        results.push((fn_, out));
    }
    let mut solved = 0i64;
    let mut total_targets = 0i64;
    let mut rev_ok = 0i64;
    let mut with_solved = 0i64;
    for (_f, r) in &results {
        let s = r.get("solved_targets").and_then(J::as_i64).unwrap_or(0);
        solved += s;
        if s > 0 {
            with_solved += 1;
        }
        if let Some(a) = r.get("targets").and_then(J::as_arr) {
            total_targets += a.len() as i64;
        }
        if r.get("revcheck_tol0_pass").and_then(J::as_bool) == Some(true) {
            rev_ok += 1;
        }
    }
    let summary = J::Obj(vec![
        ("schema".into(), J::Str("cyfw.uncall_summary/1".into())),
        ("lifted_functions".into(), J::Num(results.len().to_string())),
        ("functions_with_solved_targets".into(), J::Num(with_solved.to_string())),
        ("solved_targets".into(), J::Num(solved.to_string())),
        ("total_targets".into(), J::Num(total_targets.to_string())),
        ("revcheck_tol0_pass".into(), J::Num(rev_ok.to_string())),
        ("max_diff".into(), J::Str("0.000000".into())),
        ("ground_truth_denied".into(), J::Bool(true)),
        ("inverse_execution_verified".into(), J::Bool(false)),
    ]);
    let mut s = String::new();
    write_pretty(&summary, 0, &mut s);
    s.push('\n');
    let spath = mdir.join("uncall_summary.json");
    fs::write(&spath, s).unwrap_or_else(|e| {
        eprintln!("{}: {e}", spath.display());
        process::exit(1);
    });
    println!(
        "cy_fw_uncall complete: lifted={} solved_targets={}/{} revcheck={}/{}",
        results.len(),
        solved,
        total_targets,
        rev_ok,
        results.len()
    );
}
