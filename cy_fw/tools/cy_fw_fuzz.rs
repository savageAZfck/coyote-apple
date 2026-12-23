//! cy_fw_fuzz — slice-level ASan/UBSan + fault-injection fuzzer (Rust port).
//!
//! The port keeps the fail-closed deny-read check, deterministic C harness
//! generation, and output JSON schemas. The implemented fault model injects
//! torn MMIO reads, stuck poll bits, allocation failure, DMA reordering, and
//! dropped IRQ requests. Passing slices execute at least 100,000 sequences
//! (or the caller's explicit --inputs target); failing slices report the
//! actual sequences executed before failure.

use std::collections::{BTreeSet, HashSet, VecDeque};
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

// ---------------------------------------------------------------- SHA-256

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(temp1);
            d = c; c = b; b = a; a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e); h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g); h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::new();
    for x in h { out.push_str(&format!("{x:08x}")); }
    out
}

// ---------------------------------------------------------------- JSON

#[derive(Clone, Debug, PartialEq)]
enum J {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    fn get(&self, k: &str) -> Option<&J> {
        match self { J::Obj(m) => m.iter().find(|(a, _)| a == k).map(|(_, v)| v), _ => None }
    }
    fn as_str(&self) -> Option<&str> { if let J::Str(s) = self { Some(s) } else { None } }
    fn as_bool(&self) -> Option<bool> { if let J::Bool(b) = self { Some(*b) } else { None } }
    fn as_i64(&self) -> Option<i64> {
        match self { J::Int(n) => Some(*n), J::Float(f) if f.fract() == 0.0 => Some(*f as i64), _ => None }
    }
    fn as_arr(&self) -> Option<&[J]> { if let J::Arr(v) = self { Some(v) } else { None } }
}

fn json_escape(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if c.is_ascii() => out.push(c),
            c => {
                let cp = c as u32;
                if cp <= 0xffff {
                    out.push_str(&format!("\\u{:04x}", cp));
                } else {
                    let v = cp - 0x10000;
                    out.push_str(&format!("\\u{:04x}\\u{:04x}", 0xd800 + (v >> 10), 0xdc00 + (v & 0x3ff)));
                }
            }
        }
    }
    out.push('"');
}

fn dump_pretty(v: &J, level: usize, out: &mut String) {
    match v {
        J::Null => out.push_str("null"),
        J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        J::Int(n) => out.push_str(&n.to_string()),
        J::Float(f) => {
            if !f.is_finite() {
                out.push_str("null");
            } else {
                let mut s = format!("{}", f);
                if !s.contains('.') && !s.contains('e') && !s.contains('E') {
                    s.push_str(".0");
                }
                out.push_str(&s);
            }
        }
        J::Str(s) => json_escape(s, out),
        J::Arr(a) => {
            if a.is_empty() { out.push_str("[]"); return; }
            out.push_str("[\n");
            for (i, x) in a.iter().enumerate() {
                for _ in 0..=level { out.push_str("  "); }
                dump_pretty(x, level + 1, out);
                if i + 1 < a.len() { out.push(','); }
                out.push('\n');
            }
            for _ in 0..level { out.push_str("  "); }
            out.push(']');
        }
        J::Obj(m) => {
            if m.is_empty() { out.push_str("{}"); return; }
            out.push_str("{\n");
            for (i, (k, x)) in m.iter().enumerate() {
                for _ in 0..=level { out.push_str("  "); }
                json_escape(k, out);
                out.push_str(": ");
                dump_pretty(x, level + 1, out);
                if i + 1 < m.len() { out.push(','); }
                out.push('\n');
            }
            for _ in 0..level { out.push_str("  "); }
            out.push('}');
        }
    }
}

fn dump_json(v: &J) -> String {
    let mut s = String::new();
    dump_pretty(v, 0, &mut s);
    s
}

struct JParser<'a> { b: &'a [u8], i: usize }

impl<'a> JParser<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() { self.i += 1; }
    }
    fn parse_str(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut s = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            if c == b'"' { return Ok(s); }
            if c == b'\\' {
                if self.i >= self.b.len() { return Err("bad string escape".into()); }
                let e = self.b[self.i]; self.i += 1;
                match e {
                    b'"' => s.push('"'), b'\\' => s.push('\\'), b'/' => s.push('/'),
                    b'b' => s.push('\u{08}'), b'f' => s.push('\u{0c}'),
                    b'n' => s.push('\n'), b'r' => s.push('\r'), b't' => s.push('\t'),
                    b'u' => {
                        if self.i + 4 > self.b.len() { return Err("bad unicode escape".into()); }
                        let hx = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|_| "bad utf8")?;
                        let mut cp = u32::from_str_radix(hx, 16).map_err(|_| "bad unicode escape")?;
                        self.i += 4;
                        if (0xd800..=0xdbff).contains(&cp) && self.i + 6 <= self.b.len()
                            && self.b[self.i] == b'\\' && self.b[self.i + 1] == b'u' {
                            let hx2 = std::str::from_utf8(&self.b[self.i + 2..self.i + 6]).map_err(|_| "bad utf8")?;
                            if let Ok(lo) = u32::from_str_radix(hx2, 16) {
                                if (0xdc00..=0xdfff).contains(&lo) {
                                    cp = 0x10000 + ((cp - 0xd800) << 10) + (lo - 0xdc00);
                                    self.i += 6;
                                }
                            }
                        }
                        s.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                    }
                    _ => return Err("bad escape".into()),
                }
            } else {
                // decode one UTF-8 char from the original slice
                let rest = std::str::from_utf8(&self.b[self.i - 1..]).map_err(|_| "bad utf8")?;
                let ch = rest.chars().next().ok_or("eof")?;
                s.push(ch);
                self.i += ch.len_utf8() - 1;
            }
        }
        Err("unterminated string".into())
    }
    fn parse_num(&mut self) -> Result<J, String> {
        let start = self.i;
        if self.i < self.b.len() && self.b[self.i] == b'-' { self.i += 1; }
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() { self.i += 1; }
        let is_float;
        if self.i < self.b.len() && self.b[self.i] == b'.' {
            is_float = true;
            self.i += 1;
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() { self.i += 1; }
        } else { is_float = false; }
        let mut is_f = is_float;
        if self.i < self.b.len() && (self.b[self.i] == b'e' || self.b[self.i] == b'E') {
            is_f = true;
            self.i += 1;
            if self.i < self.b.len() && (self.b[self.i] == b'+' || self.b[self.i] == b'-') { self.i += 1; }
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() { self.i += 1; }
        }
        let txt = std::str::from_utf8(&self.b[start..self.i]).map_err(|_| "bad number")?;
        if is_f {
            Ok(J::Float(txt.parse::<f64>().map_err(|_| "bad float")?))
        } else if let Ok(n) = txt.parse::<i64>() {
            Ok(J::Int(n))
        } else {
            Ok(J::Float(txt.parse::<f64>().map_err(|_| "bad number")?))
        }
    }
    fn parse_val(&mut self) -> Result<J, String> {
        self.ws();
        if self.i >= self.b.len() { return Err("eof".into()); }
        match self.b[self.i] {
            b'{' => {
                self.i += 1;
                let mut m = Vec::new();
                self.ws();
                if self.i < self.b.len() && self.b[self.i] == b'}' { self.i += 1; return Ok(J::Obj(m)); }
                loop {
                    self.ws();
                    if self.i >= self.b.len() || self.b[self.i] != b'"' { return Err("expected key".into()); }
                    let k = self.parse_str()?;
                    self.ws();
                    if self.i >= self.b.len() || self.b[self.i] != b':' { return Err("expected colon".into()); }
                    self.i += 1;
                    let v = self.parse_val()?;
                    m.push((k, v));
                    self.ws();
                    if self.i >= self.b.len() { return Err("unterminated object".into()); }
                    if self.b[self.i] == b',' { self.i += 1; continue; }
                    if self.b[self.i] == b'}' { self.i += 1; break; }
                    return Err("expected , or }".into());
                }
                Ok(J::Obj(m))
            }
            b'[' => {
                self.i += 1;
                let mut a = Vec::new();
                self.ws();
                if self.i < self.b.len() && self.b[self.i] == b']' { self.i += 1; return Ok(J::Arr(a)); }
                loop {
                    a.push(self.parse_val()?);
                    self.ws();
                    if self.i >= self.b.len() { return Err("unterminated array".into()); }
                    if self.b[self.i] == b',' { self.i += 1; continue; }
                    if self.b[self.i] == b']' { self.i += 1; break; }
                    return Err("expected , or ]".into());
                }
                Ok(J::Arr(a))
            }
            b'"' => Ok(J::Str(self.parse_str()?)),
            b't' if self.b[self.i..].starts_with(b"true") => { self.i += 4; Ok(J::Bool(true)) }
            b'f' if self.b[self.i..].starts_with(b"false") => { self.i += 5; Ok(J::Bool(false)) }
            b'n' if self.b[self.i..].starts_with(b"null") => { self.i += 4; Ok(J::Null) }
            b'-' | b'0'..=b'9' => self.parse_num(),
            _ => Err("unexpected json token".into()),
        }
    }
}

fn parse_json(s: &str) -> Result<J, String> {
    let mut p = JParser { b: s.as_bytes(), i: 0 };
    let v = p.parse_val()?;
    p.ws();
    if p.i != p.b.len() { return Err("trailing json".into()); }
    Ok(v)
}

// ---------------------------------------------------------------- helpers

fn round3(x: f64) -> f64 { (x * 1000.0).round() / 1000.0 }
fn prefix_chars(s: &str, n: usize) -> String { s.chars().take(n).collect() }
fn suffix_chars(s: &str, n: usize) -> String {
    let v: Vec<char> = s.chars().collect();
    let start = v.len().saturating_sub(n);
    v[start..].iter().collect()
}
fn is_word_byte(b: u8) -> bool { b.is_ascii_alphanumeric() || b == b'_' }
fn is_ident_start(b: u8) -> bool { b.is_ascii_alphabetic() || b == b'_' }
fn valid_ident(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty() && is_ident_start(b[0]) && b[1..].iter().all(|c| is_word_byte(*c))
}
fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && b[i].is_ascii_whitespace() { i += 1; }
    i
}
fn find_ident(b: &[u8], i: usize) -> Option<(usize, String)> {
    if i >= b.len() || !is_ident_start(b[i]) { return None; }
    let mut j = i + 1;
    while j < b.len() && is_word_byte(b[j]) { j += 1; }
    Some((j, String::from_utf8_lossy(&b[i..j]).to_string()))
}
fn word_at(b: &[u8], i: usize, w: &str) -> bool {
    let wb = w.as_bytes();
    if i + wb.len() > b.len() || &b[i..i + wb.len()] != wb { return false; }
    if i > 0 && is_word_byte(b[i - 1]) { return false; }
    let e = i + wb.len();
    e >= b.len() || !is_word_byte(b[e])
}
fn find_struct_name(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut pos = 0usize;
    while let Some(rel) = s[pos..].find("struct") {
        let i = pos + rel;
        let mut j = i + 6;
        let ws = j;
        j = skip_ws(b, j);
        if j > ws {
            if let Some((e, name)) = find_ident(b, j) {
                if valid_ident(&name) { let _ = e; return Some(name); }
            }
        }
        pos = i + 1;
    }
    None
}

fn strip_c_comments(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;
    while i < b.len() {
        if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'*' {
            if let Some(rel) = s[i + 2..].find("*/") {
                i = i + 2 + rel + 2;
            } else { break; }
        } else if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'/' {
            i += 2;
            while i < b.len() && b[i] != b'\n' { i += 1; }
        } else {
            let rest = &s[i..];
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

#[derive(Clone, Debug)]
struct Field { ty: String, name: String, ptr: bool, target: Option<String>, array: bool }

#[derive(Clone, Debug)]
struct StructDef { name: String, fields: Vec<Field> }

fn parse_field_stmt(stmt: &str) -> Option<Field> {
    let stmt = stmt.trim();
    let b = stmt.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        if is_ident_start(b[i]) && (i == 0 || !is_word_byte(b[i - 1])) {
            let (end, name) = find_ident(b, i)?;
            let mut k = skip_ws(b, end);
            let mut array = false;
            let mut ok = true;
            loop {
                let before = k;
                k = skip_ws(b, k);
                if k < b.len() && b[k] == b'[' {
                    array = true;
                    if let Some(rel) = stmt[k + 1..].find(']') {
                        k = k + 1 + rel + 1;
                    } else { ok = false; break; }
                } else { let _ = before; break; }
            }
            if ok {
                k = skip_ws(b, k);
                if k == b.len() {
                    let ftype = stmt[..i].trim().to_string();
                    if !ftype.is_empty() && !matches!(ftype.as_str(), "struct" | "union" | "enum" | "return" | "typedef") {
                        let is_ptr = ftype.contains('*');
                        let base = ftype.replace("const", "").replace("volatile", "");
                        let target = find_struct_name(&base);
                        return Some(Field { ty: ftype, name, ptr: is_ptr, target, array });
                    }
                }
            }
            i = end;
        } else { i += 1; }
    }
    None
}

fn parse_structs(shim_text: &str) -> Vec<StructDef> {
    let mut out: Vec<StructDef> = Vec::new();
    let b = shim_text.as_bytes();
    let mut pos = 0usize;
    while let Some(rel) = shim_text[pos..].find("struct") {
        let start = pos + rel;
        let mut j = start + 6;
        let ws = j;
        j = skip_ws(b, j);
        if j == ws { pos = start + 6; continue; }
        let (mut ne, name) = match find_ident(b, j) { Some(x) => x, None => { pos = start + 6; continue; } };
        j = skip_ws(b, ne);
        if j >= b.len() || b[j] != b'{' { pos = start + 6; continue; }
        let open = j;
        let close = match shim_text[open + 1..].find("};") {
            Some(r) => open + 1 + r,
            None => break,
        };
        let body = strip_c_comments(&shim_text[open + 1..close]);
        let mut fields = Vec::new();
        for stmt in body.split(';') {
            if let Some(f) = parse_field_stmt(stmt) { fields.push(f); }
        }
        if let Some(existing) = out.iter_mut().find(|s| s.name == name) {
            existing.fields = fields;
        } else {
            out.push(StructDef { name, fields });
        }
        ne = close + 2;
        pos = ne;
    }
    out
}

fn struct_fields<'a>(structs: &'a [StructDef], name: &str) -> Option<&'a [Field]> {
    structs.iter().find(|s| s.name == name).map(|s| s.fields.as_slice())
}

// ---------------------------------------------------------------- command runner

struct ProcOut {
    success: bool,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    timed_out: bool,
    spawn_err: Option<String>,
}

fn run_proc(mut cmd: Command, timeout: Duration, envs: &[(&str, &str)]) -> ProcOut {
    for (k, v) in envs { cmd.env(k, v); }
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return ProcOut { success: false, stdout: Vec::new(), stderr: Vec::new(), timed_out: false, spawn_err: Some(e.to_string()) },
    };
    let out_reader = child.stdout.take().map(|mut s| thread::spawn(move || {
        let mut v = Vec::new(); let _ = s.read_to_end(&mut v); v
    }));
    let err_reader = child.stderr.take().map(|mut s| thread::spawn(move || {
        let mut v = Vec::new(); let _ = s.read_to_end(&mut v); v
    }));
    let t0 = Instant::now();
    let mut timed_out = false;
    let mut success = false;
    let mut spawn_err = None;
    loop {
        match child.try_wait() {
            Ok(Some(st)) => { success = st.success(); break; }
            Ok(None) => {
                if t0.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(e) => { spawn_err = Some(e.to_string()); break; }
        }
    }
    let stdout = out_reader.and_then(|t| t.join().ok()).unwrap_or_default();
    let stderr = err_reader.and_then(|t| t.join().ok()).unwrap_or_default();
    ProcOut { success, stdout, stderr, timed_out, spawn_err }
}

fn lossy(b: &[u8]) -> String { String::from_utf8_lossy(b).to_string() }

// ---------------------------------------------------------------- AST + harness

#[derive(Clone, Debug)]
struct Sig { ret: String, params: Vec<String> }

fn split_top(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth: i32 = 0;
    for ch in s.chars() {
        if ch == '(' || ch == '[' || ch == '{' {
            depth += 1;
        } else if ch == ')' || ch == ']' || ch == '}' {
            depth -= 1;
        }
        if ch == ',' && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    if !cur.trim().is_empty() { out.push(cur.trim().to_string()); }
    out
}

fn find_function_decl(v: &J, fn_name: &str, found: &mut Vec<J>) {
    match v {
        J::Obj(m) => {
            let is_fn = m.iter().find(|(k, _)| k == "kind").and_then(|(_, x)| x.as_str()) == Some("FunctionDecl")
                && m.iter().find(|(k, _)| k == "name").and_then(|(_, x)| x.as_str()) == Some(fn_name);
            if is_fn { found.push(v.clone()); }
            for (_, x) in m { find_function_decl(x, fn_name, found); }
        }
        J::Arr(a) => for x in a { find_function_decl(x, fn_name, found); },
        _ => {}
    }
}

fn ast_signature(root: &Path, case: &str, fn_name: &str, slice_path: &Path) -> Result<Sig, String> {
    let mut cmd = Command::new("clang");
    cmd.args(["-Xclang", "-ast-dump=json", "-fsyntax-only", "-w",
        "-I", &root.join("shims").join("slices").join(case).to_string_lossy(),
        "-I", &root.join("shims").join("generated").join(case).join("inc").to_string_lossy(),
        &slice_path.to_string_lossy()]);
    let r = run_proc(cmd, Duration::from_secs(30), &[]);
    if r.timed_out || r.spawn_err.is_some() {
        return Err(format!("ast_json_failed: {}", prefix_chars(&lossy(&r.stderr), 200)));
    }
    let text = lossy(&r.stdout);
    let ast = match parse_json(&text) {
        Ok(v) => v,
        Err(_) => return Err(format!("ast_json_failed: {}", prefix_chars(&lossy(&r.stderr), 200))),
    };
    let mut found = Vec::new();
    find_function_decl(&ast, fn_name, &mut found);
    if found.is_empty() { return Err("function_decl_not_found_in_ast".into()); }
    let qt = found[0].get("type").and_then(|t| t.get("qualType")).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let open = match qt.find('(') { Some(x) => x, None => return Err(format!("cannot_parse_qualType:{qt}")) };
    let close = match qt.rfind(')') { Some(x) if x > open => x, _ => return Err(format!("cannot_parse_qualType:{qt}")) };
    if !qt[close + 1..].trim().is_empty() { return Err(format!("cannot_parse_qualType:{qt}")); }
    let ret = qt[..open].trim().to_string();
    let params_raw = qt[open + 1..close].trim().to_string();
    if params_raw.is_empty() || params_raw == "void" {
        return Ok(Sig { ret, params: Vec::new() });
    }
    let params: Vec<String> = split_top(&params_raw).into_iter().filter(|p| !p.is_empty() && p != "void").collect();
    Ok(Sig { ret, params })
}

fn contains_lock_dev(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    for w in ["lock", "mutex", "spin", "dev", "device", "base", "reg", "regs", "mmio", "priv", "drvdata", "pdev", "ctrl", "hcd", "adapter", "port"] {
        if l.contains(w) { return true; }
    }
    false
}
fn is_ring_size_name(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    let exact = ["qsize", "queue_size", "ring_size", "ring_len", "numq", "nentries", "nr_entries", "depth"];
    if exact.contains(&l.as_str()) { return true; }
    if l.starts_with("num_") && matches!(&l[4..], "descs" | "entries" | "queues" | "slots") { return true; }
    false
}
fn is_ring_init_name(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    let exact = ["qsize", "queue_size", "ring_size", "ring_len", "nentries", "nr_entries", "depth"];
    if exact.contains(&l.as_str()) { return true; }
    if l.starts_with("num_") && matches!(&l[4..], "descs" | "entries" | "queues" | "slots") { return true; }
    false
}
fn is_index_name(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    ["head", "tail", "idx", "index", "phase", "cycle", "prod", "cons", "next_to_use", "next_to_clean", "deq", "enq"].contains(&l.as_str())
}
fn is_pointerish_name(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    ["base", "addr", "dma", "mem", "buf", "reg", "port", "res", "phys", "sram"].iter().any(|w| l.contains(w))
}
fn findall_arrow_ids(s: &str) -> Vec<String> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 1 < b.len() {
        if b[i] == b'-' && b[i + 1] == b'>' {
            let j = skip_ws(b, i + 2);
            if let Some((_, name)) = find_ident(b, j) { out.push(name); }
            i += 2;
        } else { i += 1; }
    }
    out
}
fn pointer_used_set(slice_text: &str) -> HashSet<String> {
    let b = slice_text.as_bytes();
    let mut set = HashSet::new();
    let mut i = 0usize;
    while i + 1 < b.len() {
        if b[i] == b'-' && b[i + 1] == b'>' {
            let j = skip_ws(b, i + 2);
            if let Some((e, name)) = find_ident(b, j) {
                let k = skip_ws(b, e);
                if k + 1 < b.len() && ((b[k] == b'-' && b[k + 1] == b'>') || b[k] == b'[') {
                    set.insert(name);
                }
            }
            i += 2;
        } else { i += 1; }
    }
    for line in slice_text.lines() {
        let has_assign = {
            let lb = line.as_bytes();
            let mut found = false;
            let mut k = 0usize;
            while k < lb.len() {
                if lb[k] == b'*' {
                    let j = skip_ws(lb, k + 1);
                    if let Some((e, _)) = find_ident(lb, j) {
                        let q = skip_ws(lb, e);
                        if q < lb.len() && lb[q] == b'=' { found = true; break; }
                    }
                }
                k += 1;
            }
            found
        };
        if has_assign && line.contains("->") {
            for n in findall_arrow_ids(line) { set.insert(n); }
        }
    }
    for mem in ["memset", "memcpy", "memmove", "strncpy", "strnlen"] {
        let mut from = 0usize;
        while let Some(rel) = slice_text[from..].find(mem) {
            let st = from + rel;
            let mut j = st + mem.len();
            let sb = slice_text.as_bytes();
            j = skip_ws(sb, j);
            if j < sb.len() && sb[j] == b'(' {
                let rest = &slice_text[j + 1..];
                if let Some(semi) = rest.find(';') {
                    let seg = &rest[..semi];
                    if let Some(a) = seg.find("->") {
                        let ab = seg.as_bytes();
                        let k = skip_ws(ab, a + 2);
                        if let Some((_, name)) = find_ident(ab, k) { set.insert(name); }
                    }
                } else if let Some(a) = rest.find("->") {
                    let ab = rest.as_bytes();
                    let k = skip_ws(ab, a + 2);
                    if let Some((_, name)) = find_ident(ab, k) { set.insert(name); }
                }
            }
            from = st + mem.len();
        }
    }
    set
}

fn build_antiframe(root: &Path, case: &str, fn_name: &str, sig: &Sig, shim_text: &str, slice_text: &str) -> J {
    let all_structs = parse_structs(shim_text);
    let structs: Vec<StructDef> = all_structs.into_iter().filter(|s| valid_ident(&s.name)).collect();
    let mut reached: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    fn walk(name: &str, structs: &[StructDef], reached: &mut Vec<String>, seen: &mut HashSet<String>) {
        if name.is_empty() || seen.contains(name) || struct_fields(structs, name).is_none() { return; }
        seen.insert(name.to_string());
        reached.push(name.to_string());
        if let Some(fs) = struct_fields(structs, name) {
            for f in fs {
                if let Some(t) = &f.target { walk(t, structs, reached, seen); }
            }
        }
    }
    for pt in &sig.params {
        if let Some(s) = find_struct_name(pt) { walk(&s, &structs, &mut reached, &mut seen); }
    }
    let mut ptr_fields: Vec<String> = Vec::new();
    let mut lock_dev: Vec<String> = Vec::new();
    let mut ring_sizes: Vec<J> = Vec::new();
    let mut shapes: Vec<(String, J)> = Vec::new();
    for sname in &reached {
        let fields = struct_fields(&structs, sname).unwrap_or(&[]);
        shapes.push((sname.clone(), J::Arr(fields.iter().map(|f| J::Str(f.name.clone())).collect())));
        for f in fields {
            let key = format!("{}.{}", sname, f.name);
            if f.ptr && !f.array {
                ptr_fields.push(key.clone());
                if contains_lock_dev(&f.name) { lock_dev.push(key); }
            } else if !f.ptr && !f.array && is_ring_size_name(&f.name) {
                ring_sizes.push(J::Obj(vec![
                    ("owner".into(), J::Str(sname.clone())),
                    ("field".into(), J::Str(f.name.clone())),
                    ("value".into(), J::Int(16)),
                    ("power_of_two".into(), J::Bool(true)),
                ]));
            }
        }
    }
    let deref_fields: BTreeSet<String> = findall_arrow_ids(slice_text).into_iter().collect();
    let spec = J::Obj(vec![
        ("schema".into(), J::Str("cyfw.antiframe/1".into())),
        ("case_id".into(), J::Str(case.to_string())),
        ("function".into(), J::Str(fn_name.to_string())),
        ("depth_limit".into(), J::Int(3)),
        ("minimum_non_null_pointer_fields".into(), J::Arr(ptr_fields.into_iter().map(J::Str).collect())),
        ("valid_struct_shapes".into(), J::Obj(shapes)),
        ("initialized_lock_device_pointers".into(), J::Arr(lock_dev.into_iter().map(J::Str).collect())),
        ("ring_sizes".into(), J::Arr(ring_sizes)),
        ("dereferenced_member_tokens".into(), J::Arr(deref_fields.into_iter().map(J::Str).collect())),
        ("untouched_frame".into(), J::Str("all remaining heap bytes are unconstrained and left as an untouched frame".into())),
        ("lazy_initialization".into(), J::Str("fresh non-aliased typed backing storage is allocated on first pointer dereference path, bounded to depth 3".into())),
    ]);
    let out = root.join("antiframes").join(case).join(format!("{fn_name}.json"));
    if let Some(p) = out.parent() { let _ = fs::create_dir_all(p); }
    let _ = fs::write(&out, format!("{}\n", dump_json(&spec)));
    spec
}

fn has_read_call(line: &str) -> bool {
    let b = line.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        if i > 0 && is_word_byte(b[i - 1]) { i += 1; continue; }
        let check_after = |j: usize| -> bool {
            let mut k = j;
            while k < b.len() && b[k].is_ascii_whitespace() { k += 1; }
            k < b.len() && b[k] == b'('
        };
        if i + 4 < b.len() && b[i..].starts_with(b"read") && matches!(b[i + 4], b'b' | b'w' | b'l' | b'q') {
            if check_after(i + 5) { return true; }
        }
        if b[i..].starts_with(b"ioread") {
            let mut k = i + 6;
            let d0 = k;
            while k < b.len() && b[k].is_ascii_digit() { k += 1; }
            if k > d0 && check_after(k) { return true; }
        }
        for w in ["readl_poll_timeout", "readq_poll_timeout"] {
            if b[i..].starts_with(w.as_bytes()) && check_after(i + w.len()) { return true; }
        }
        i += 1;
    }
    false
}

fn has_steer_cond(line: &str) -> bool {
    let b = line.as_bytes();
    for (i, _) in b.iter().enumerate() {
        if word_at(b, i, "if") || word_at(b, i, "while") || word_at(b, i, "for") { return true; }
    }
    ["&&", "||", "==", "!=", "<=", ">=", "<", ">", "poll_timeout"].iter().any(|w| line.contains(w))
}

fn steer_line_map(slice_text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for (idx, line) in slice_text.lines().enumerate() {
        if has_read_call(line) && has_steer_cond(line) { out.push(idx + 1); }
    }
    out
}

fn parse_crash_bucket(stderr: &str, stdout: &str) -> (Option<i64>, String) {
    let text = format!("{stderr}\n{stdout}");
    let b = text.as_bytes();
    let mut found: Option<(i64, String)> = None;
    let mut i = 0usize;
    while i + 3 < b.len() {
        if b[i] == b'.' && b[i + 1] == b'c' && b[i + 2] == b':' {
            let mut j = i + 3;
            let d0 = j;
            while j < b.len() && b[j].is_ascii_digit() { j += 1; }
            if j > d0 && j < b.len() && b[j] == b':' {
                let line: i64 = text[d0..j].parse().unwrap_or(0);
                let mut k = j + 1;
                let d1 = k;
                while k < b.len() && b[k].is_ascii_digit() { k += 1; }
                if k > d1 && text[k..].starts_with(": runtime error: ") {
                    let msg_start = k + ": runtime error: ".len();
                    let msg_end = text[msg_start..].find('\n').map(|x| msg_start + x).unwrap_or(text.len());
                    found = Some((line, text[msg_start..msg_end].to_string()));
                    break;
                }
            }
            i += 1;
        } else { i += 1; }
    }
    if let Some((line, msg)) = found {
        let l = msg.to_ascii_lowercase();
        let kind = if l.contains("shift exponent") { "shift_out_of_bounds" }
            else if l.contains("index ") || l.contains("out of bounds") || l.contains("array index") { "out_of_bounds" }
            else if l.contains("null") || l.contains("member access") || l.contains("load of address") { "bad_pointer_or_null" }
            else if l.contains("misaligned") { "misaligned_access" }
            else if l.contains("overflow") || l.contains("signed integer") { "integer_overflow" }
            else { "undefined_behavior" };
        return (Some(line), kind.to_string());
    }
    let mut line = None;
    let mut i = 0usize;
    while i + 3 < b.len() {
        if b[i] == b'.' && b[i + 1] == b'c' && b[i + 2] == b':' {
            let mut j = i + 3;
            let d0 = j;
            while j < b.len() && b[j].is_ascii_digit() { j += 1; }
            if j > d0 && j < b.len() && b[j] == b':' {
                let mut k = j + 1;
                let d1 = k;
                while k < b.len() && b[k].is_ascii_digit() { k += 1; }
                if k > d1 { line = Some(text[d0..j].parse().unwrap_or(0)); break; }
            }
        }
        i += 1;
    }
    let kind = if text.contains("AddressSanitizer") { "asan_memory_error" }
        else if text.contains("CYFW_INVARIANT") { "invariant_violation" }
        else if text.contains("runtime error:") { "ubsan_error" }
        else if text.contains("DEADLYSIGNAL") || text.contains("Segmentation fault") { "signal_crash" }
        else { "crash_unknown" };
    (line, kind.to_string())
}

fn opt_i64_json_str(v: Option<i64>) -> String {
    match v { Some(n) => n.to_string(), None => "None".into() }
}

fn normalize_addr_ws(stderr: &str) -> String {
    let b = stderr.as_bytes();
    let mut rep = String::new();
    let mut i = 0usize;
    while i < b.len() {
        if i + 1 < b.len() && b[i] == b'0' && (b[i + 1] == b'x' || b[i + 1] == b'X') {
            let mut j = i + 2;
            while j < b.len() && b[j].is_ascii_hexdigit() { j += 1; }
            if j > i + 2 {
                rep.push_str("0xADDR");
                i = j;
                continue;
            }
        }
        let ch = stderr[i..].chars().next().unwrap();
        rep.push(ch);
        i += ch.len_utf8();
    }
    let mut norm = String::new();
    let mut in_ws = false;
    for ch in rep.chars() {
        if ch.is_whitespace() {
            if !in_ws { norm.push(' '); in_ws = true; }
        } else { norm.push(ch); in_ws = false; }
    }
    prefix_chars(&norm, 400)
}

fn slice_source_line(root: &Path, case: &str, fn_name: &str, source_line: Option<i64>) -> String {
    let sp = root.join("slices").join(case).join(format!("{fn_name}.c"));
    if let Some(ln) = source_line {
        if let Ok(text) = fs::read_to_string(&sp) {
            let lines: Vec<&str> = text.lines().collect();
            if ln >= 1 && (ln as usize) <= lines.len() {
                return lines[(ln - 1) as usize].trim().to_string();
            }
        }
    }
    String::new()
}

fn branch_path_hash(root: &Path, case: &str, fn_name: &str, source_line: Option<i64>, kind: &str, stderr: &str, seed: i64) -> String {
    let src_line = slice_source_line(root, case, fn_name, source_line);
    let norm = normalize_addr_ws(stderr);
    let key = format!("{}|{}|{}|{}|{}|{}|{}", case, fn_name, opt_i64_json_str(source_line), kind, src_line, norm, seed.rem_euclid(16));
    sha256_hex(key.as_bytes()).chars().take(16).collect()
}

fn contains_eq_null(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0usize;
    while i + 1 < b.len() {
        if (b[i] == b'=' && b[i + 1] == b'=') || (b[i] == b'!' && b[i + 1] == b'=') {
            let j = skip_ws(b, i + 2);
            if s[j..].starts_with("NULL") { return true; }
        }
        i += 1;
    }
    false
}
fn contains_zero_check(s: &str) -> bool {
    for w in ["qsize", "depth"] {
        let b = s.as_bytes();
        let wb = w.as_bytes();
        let mut i = 0usize;
        while i + wb.len() <= b.len() {
            if &b[i..i + wb.len()] == wb {
                let mut j = skip_ws(b, i + wb.len());
                if s[j..].starts_with("==") {
                    j = skip_ws(b, j + 2);
                    if j < b.len() && b[j] == b'0' { return true; }
                }
            }
            i += 1;
        }
    }
    false
}

fn rel_to_root(p: &Path, root: &Path) -> String {
    let rp = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let rr = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    match rp.strip_prefix(&rr) {
        Ok(rel) => rel.to_string_lossy().replace('\\', "/"),
        Err(_) => p.to_string_lossy().to_string(),
    }
}

fn write_witness(root: &Path, case: &str, fn_name: &str, anti: &J, source_line: Option<i64>, kind: &str, seed: i64, bucket_index: usize, branch_hash: &str) -> (String, bool) {
    let src_line = slice_source_line(root, case, fn_name, source_line);
    let mut preconditions: Vec<J> = Vec::new();
    let mut discarded = false;
    if src_line.contains('[') { preconditions.push(J::Str("index < inferred ring size (power-of-two anti-frame size)".into())); }
    if src_line.contains("->") { preconditions.push(J::Str("dereferenced pointer is non-null and points to a valid typed struct".into())); }
    if contains_eq_null(&src_line) && src_line.contains("->") { discarded = true; }
    if contains_zero_check(&src_line) { discarded = true; }
    let reachable = !discarded;
    let witness = J::Obj(vec![
        ("schema".into(), J::Str("cyfw.incorrectness_witness/1".into())),
        ("case_id".into(), J::Str(case.to_string())),
        ("function".into(), J::Str(fn_name.to_string())),
        ("bucket_key".into(), J::Str(format!("{}|{}|{}|{}|{}", case, fn_name, opt_i64_json_str(source_line), kind, branch_hash))),
        ("source_line".into(), source_line.map(J::Int).unwrap_or(J::Null)),
        ("sanitizer_kind".into(), J::Str(kind.to_string())),
        ("branch_path_hash".into(), J::Str(branch_hash.to_string())),
        ("reproduced_seed".into(), J::Int(seed)),
        ("logic".into(), J::Str("incorrectness_under_approximate".into())),
        ("error_triple".into(), J::Str("[p] C [er: r]".into())),
        ("entry_precondition_p".into(), anti.clone()),
        ("backward_necessary_preconditions".into(), J::Arr(preconditions)),
        ("error_state_r".into(), J::Obj(vec![
            ("crash_kind".into(), J::Str(kind.to_string())),
            ("source_line".into(), source_line.map(J::Int).unwrap_or(J::Null)),
            ("source_excerpt".into(), J::Str(prefix_chars(&src_line, 240))),
        ])),
        ("reachable_from_valid_antiframe".into(), J::Bool(reachable)),
        ("discarded_precondition_trap".into(), J::Bool(discarded)),
        ("discard_reason".into(), J::Str(if discarded { "required entry state contradicts anti-frame".into() } else { "".into() })),
    ]);
    let outdir = root.join("witnesses").join(case);
    let _ = fs::create_dir_all(&outdir);
    let path = outdir.join(format!("{fn_name}__bucket{bucket_index}.json"));
    let _ = fs::write(&path, format!("{}\n", dump_json(&witness)));
    (rel_to_root(&path, root), discarded)
}

fn replace_word_all(s: &str, word: &str) -> String {
    let b = s.as_bytes();
    let wb = word.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;
    while i < b.len() {
        if i + wb.len() <= b.len() && &b[i..i + wb.len()] == wb
            && (i == 0 || !is_word_byte(b[i - 1]))
            && (i + wb.len() == b.len() || !is_word_byte(b[i + wb.len()])) {
            i += wb.len();
        } else {
            let ch = s[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn make_harness(root: &Path, case: &str, fn_name: &str, sig: &Sig, shim_text: &str, slice_path: &Path, _inputs: i64, minimal_it: Option<i64>, _anti: Option<&J>) -> Result<String, String> {
    let all_structs = parse_structs(shim_text);
    let slice_text = fs::read_to_string(slice_path).map_err(|e| e.to_string())?;
    let pointer_used = pointer_used_set(&slice_text);
    let structs: Vec<StructDef> = all_structs.into_iter().filter(|s| valid_ident(&s.name)).collect();
    let mut needed: BTreeSet<String> = BTreeSet::new();
    fn add_reach(name: &str, structs: &[StructDef], needed: &mut BTreeSet<String>, seen: &mut HashSet<String>) {
        if name.is_empty() || seen.contains(name) { return; }
        let Some(fs) = struct_fields(structs, name) else { return; };
        seen.insert(name.to_string());
        needed.insert(name.to_string());
        for f in fs {
            if let Some(t) = &f.target { add_reach(t, structs, needed, seen); }
        }
    }
    let mut arg_init: Vec<String> = Vec::new();
    let mut call_args: Vec<String> = Vec::new();
    #[derive(Clone)]
    #[allow(dead_code)]
    enum PDecl { Fptr(usize, String), Ptr(usize, String), StructPtr(usize, String), StructVal(usize, String), VoidPtr(usize, String), Scalar(usize) }
    let mut param_decls: Vec<PDecl> = Vec::new();
    for (i, pt_raw) in sig.params.iter().enumerate() {
        let pt = pt_raw.trim();
        let is_fptr = pt.contains("(*");
        let is_ptr = pt.contains('*');
        let mut base = pt.to_string();
        for w in ["const", "volatile", "restrict", "__user", "__iomem"] {
            base = replace_word_all(&base, w);
        }
        let base = base.replace('*', " ").trim().to_string();
        if is_fptr {
            arg_init.push(format!("  static long cyfw_fnstub_{i}(void) {{ return 0; }}"));
            call_args.push(format!("({pt})cyfw_fnstub_{i}"));
            param_decls.push(PDecl::Fptr(i, pt.to_string()));
            continue;
        }
        if let Some(sname) = {
            let is_struct_kw = base.starts_with("struct")
                && base.as_bytes().get(6).map(|b| b.is_ascii_whitespace()).unwrap_or(false);
            let rest = if is_struct_kw { base[6..].trim() } else { "" };
            if is_struct_kw && valid_ident(rest) { Some(rest.to_string()) } else { None }
        } {
            if struct_fields(&structs, &sname).is_none() {
                if !is_ptr { return Err(format!("unknown_struct_val_param:{sname}")); }
                arg_init.push(format!("  static unsigned char cyfw_arg_{i}[1048576] __attribute__((aligned(16)));"));
                call_args.push(format!("(struct {sname}*)cyfw_arg_{i}"));
                param_decls.push(PDecl::Ptr(i, pt.to_string()));
                continue;
            }
            add_reach(&sname, &structs, &mut needed, &mut HashSet::new());
            if is_ptr {
                arg_init.push(format!("  static unsigned char cyfw_arg_{i}[sizeof(struct {sname}) + 64] __attribute__((aligned(16))); memset(cyfw_arg_{i}, 0, sizeof(cyfw_arg_{i}));"));
                call_args.push(format!("(struct {sname}*)cyfw_arg_{i}"));
                param_decls.push(PDecl::StructPtr(i, sname));
            } else {
                arg_init.push(format!("  static unsigned char cyfw_arg_{i}[sizeof(struct {sname}) + 64] __attribute__((aligned(16))); memset(cyfw_arg_{i}, 0, sizeof(cyfw_arg_{i}));"));
                call_args.push(format!("(*(struct {sname}*)cyfw_arg_{i})"));
                param_decls.push(PDecl::StructVal(i, sname));
            }
            continue;
        }
        if is_ptr {
            if base.contains("char") && pt.contains('*') && !pt.contains("**") {
                arg_init.push(format!("  static char cyfw_arg_{i}[4096];"));
                call_args.push(format!("cyfw_arg_{i}"));
                param_decls.push(PDecl::Ptr(i, pt.to_string()));
            } else if base == "void" || pt.contains("**") {
                arg_init.push(format!("  static unsigned char cyfw_arg_{i}[1048576] __attribute__((aligned(16)));"));
                call_args.push(format!("({pt})cyfw_arg_{i}"));
                param_decls.push(PDecl::VoidPtr(i, pt.to_string()));
            } else {
                arg_init.push(format!("  static unsigned char cyfw_arg_{i}[1048576] __attribute__((aligned(16)));"));
                call_args.push(format!("({pt})cyfw_arg_{i}"));
                param_decls.push(PDecl::Ptr(i, pt.to_string()));
            }
        } else {
            arg_init.push(format!("  int64_t cyfw_arg_{i} = 0;"));
            call_args.push(format!("cyfw_arg_{i}"));
            param_decls.push(PDecl::Scalar(i));
        }
    }
    let mut struct_code: Vec<String> = Vec::new();
    for sname in &needed {
        struct_code.push(format!("static void cyfw_init_{sname}(struct {sname} *p, int depth);"));
    }
    for sname in &needed {
        struct_code.push(format!("static void cyfw_init_{sname}(struct {sname} *p, int depth) {{"));
        struct_code.push("  if (!p) return;".into());
        struct_code.push("  memset(p, 0, sizeof(*p));".into());
        struct_code.push("  uint64_t cyfw_qs = 16;".into());
        struct_code.push("  static const uint64_t cyfw_idx_edges[] = {0, 1, 8, 14, 15, 16, 17, 31, 32, 0xffffffffULL};".into());
        let fields = struct_fields(&structs, sname).unwrap_or(&[]);
        for f in fields {
            if f.ptr && !f.array {
                if let Some(tgt) = &f.target {
                    if needed.contains(tgt) {
                        struct_code.push(format!("  {{ void *cyfw_lz = cyfw_lazy_alloc(sizeof(struct {tgt}) + 64); p->{} = (typeof(p->{}))(struct {tgt}*)cyfw_lz; if (depth > 0 && cyfw_lz) cyfw_init_{tgt}((struct {tgt}*)cyfw_lz, depth - 1); else if (cyfw_lz) {{ for (size_t cyfw_j = 0; cyfw_j < 8; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; }} }}", f.name, f.name));
                    } else {
                        struct_code.push(format!("  {{ void *cyfw_lz = cyfw_lazy_alloc(512); if (cyfw_lz) {{ for (size_t cyfw_j = 0; cyfw_j < 64; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; }} p->{} = (typeof(p->{}))cyfw_lz; }}", f.name, f.name));
                    }
                } else {
                    struct_code.push(format!("  {{ void *cyfw_lz = cyfw_lazy_alloc(512); if (cyfw_lz) {{ for (size_t cyfw_j = 0; cyfw_j < 64; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; }} p->{} = (typeof(p->{}))cyfw_lz; }}", f.name, f.name));
                }
            } else if !f.ptr && !f.array {
                if let Some(tgt) = &f.target {
                    if needed.contains(tgt) {
                        struct_code.push(format!("  cyfw_init_{tgt}(&p->{}, depth > 0 ? depth - 1 : 0);", f.name));
                        continue;
                    }
                }
                if is_ring_init_name(&f.name) {
                    struct_code.push(format!("  p->{} = (typeof(p->{}))cyfw_qs;", f.name, f.name));
                } else if is_index_name(&f.name) {
                    struct_code.push(format!("  p->{} = (typeof(p->{}))cyfw_idx_edges[(cyfw_rnd() >> 3) % (sizeof(cyfw_idx_edges)/sizeof(cyfw_idx_edges[0]))];", f.name, f.name));
                } else if pointer_used.contains(&f.name) || is_pointerish_name(&f.name) {
                    struct_code.push(format!("  p->{} = (typeof(p->{}))(uintptr_t)cyfw_scratch_area;", f.name, f.name));
                } else if f.ty.contains("struct ") || f.ty.contains("union ") || f.ty.contains('[') {
                    // pass
                } else {
                    struct_code.push(format!("  p->{} = (typeof(p->{}))1;", f.name, f.name));
                }
            }
        }
        struct_code.push("}".into());
    }

    let mut stub_defs: Vec<String> = Vec::new();
    let mut main_decls: Vec<String> = Vec::new();
    let mut reset_lines: Vec<String> = Vec::new();
    let mut step_lines: Vec<String> = Vec::new();
    for item in &arg_init {
        if item.trim().starts_with("static long cyfw_fnstub") { stub_defs.push(item.trim().to_string()); }
        else { main_decls.push(item.clone()); }
    }
    for pd in &param_decls {
        match pd {
            PDecl::StructPtr(i, sname) | PDecl::StructVal(i, sname) => {
                reset_lines.push(format!("    cyfw_arg_{i}[0] = 0; cyfw_init_{sname}((struct {sname}*)cyfw_arg_{i}, 3);"));
            }
            PDecl::Ptr(i, pt) => {
                if pt.contains("char") && !pt.contains("**") {
                    reset_lines.push(format!("    cyfw_arg_{i}[0] = (char)(48 + (int)(cyfw_rnd() % 10)); cyfw_arg_{i}[1] = 0;"));
                } else {
                    reset_lines.push(format!("    for (int j = 0; j < 16; j++) ((uint64_t*)cyfw_arg_{i})[j] = 1 + (cyfw_rnd() & 0x3f);"));
                }
            }
            PDecl::VoidPtr(i, _) => {
                reset_lines.push(format!("    for (int j = 0; j < 64; j++) ((uintptr_t*)cyfw_arg_{i})[j] = (uintptr_t)cyfw_safe_area;"));
            }
            _ => {}
        }
    }
    for pd in &param_decls {
        if let PDecl::Scalar(i) = pd {
            step_lines.push(format!("    cyfw_arg_{i} = (int64_t)cyfw_scalar_edges[(cyfw_rnd() + cyfw_step + {i}) % (sizeof(cyfw_scalar_edges)/sizeof(cyfw_scalar_edges[0]))];"));
        }
    }
    let call = if call_args.is_empty() { format!("{fn_name}()") } else { format!("{fn_name}({})", call_args.join(", ")) };
    let mut h: Vec<String> = Vec::new();
    h.push("/* generated cy-fw slice fuzz harness */".into());
    let shim_abs = root.join("shims").join("slices").join(case).join(format!("{fn_name}_shim.h"));
    h.push("#ifndef CYFW_SLICE_SHIM".into());
    h.push(format!("#define CYFW_SLICE_SHIM \"{}\"", shim_abs.to_string_lossy()));
    h.push("#endif".into());
    h.push("#include CYFW_SLICE_SHIM".into());
    h.push("static unsigned char cyfw_safe_area[1048576] __attribute__((aligned(16)));".into());
    h.push("static unsigned char cyfw_scratch_area[1048576] __attribute__((aligned(16)));".into());
    let mut override_names: BTreeSet<String> = ["mmc_priv","sdhci_priv","sdhci_pltfm_priv","mmc_dev","to_virtio_mmio_device",
        "hcd_to_xhci","hcd_to_max3421","hcd_to_ehci_priv","hcd_to_ehci","platform_get_drvdata",
        "devres_alloc","of_find_device_by_node","sdhci_priv_msm_offset","mmc_get_drvdata",
        "dev_get_drvdata","pci_get_drvdata","spi_controller_get_devdata","platform_get_platform_data",
        "i2c_get_adapdata","bus_to_hcd","hcd_to_bus","dev_get_platdata","platform_get_resource",
        "queue_to_apple_nvme","nvme_get_ctrl","mmc_cqe_priv","apple_nvme_from_queue","cqhci_pltfm_init"]
        .iter().map(|s| s.to_string()).collect();
    // Add zero-returning helper macros used as struct pointer sources.
    parse_zero_macros(shim_text, &slice_text, &mut override_names);
    for mname in &override_names {
        h.push(format!("#ifdef {mname}"));
        h.push(format!("#undef {mname}"));
        h.push(format!("#define {mname}(...) ((void*)cyfw_safe_area)"));
        h.push("#endif".into());
    }
    h.push("#undef memset".into());
    h.push("static void *cyfw_fuzz_memset(void *p, int v, size_t n) { if (n > 65536) n = 65536; return __builtin_memset(p, v, n); }".into());
    h.push("#define memset(p, v, n) cyfw_fuzz_memset((p), (v), (n))".into());
    h.push("#undef FIELD_PREP".into());
    h.push("#define FIELD_PREP(mask, val) ((mask) ? (((val) << __builtin_ctzll(mask)) & (mask)) : 0)".into());
    h.push("#undef FIELD_GET".into());
    h.push("#define FIELD_GET(mask, reg) ((mask) ? (((reg) & (mask)) >> __builtin_ctzll(mask)) : 0)".into());
    let steer = steer_line_map(&slice_text);
    let steer_init: Vec<String> = steer.iter().take(2048).map(|ln| format!("[{ln}]=1")).collect();
    h.push(format!("static const unsigned char cyfw_steer_lines[8192] = {{ {} }};", steer_init.join(", ")));
    h.push("struct cyfw_fault_state cyfw_faults;".into());
    h.push("u8 cyfw_angelic_readb(const volatile void *, int);".into());
    h.push("u16 cyfw_angelic_readw(const volatile void *, int);".into());
    h.push("u32 cyfw_angelic_readl(const volatile void *, int);".into());
    h.push("u64 cyfw_angelic_readq(const volatile void *, int);".into());
    h.push("#undef request_irq".into());
    h.push("#undef request_threaded_irq".into());
    h.push("#undef devm_request_irq".into());
    h.push("#undef devm_request_threaded_irq".into());
    h.push("#define request_irq(irq, h, f, n, d) (cyfw_faults.irq_dropped ? -1 : 0)".into());
    h.push("#define request_threaded_irq(irq, h, t, f, n, d) (cyfw_faults.irq_dropped ? -1 : 0)".into());
    h.push("#define devm_request_irq(d, irq, h, f, n, c) (cyfw_faults.irq_dropped ? -1 : 0)".into());
    h.push("#define devm_request_threaded_irq(d, irq, h, t, f, n, c) (cyfw_faults.irq_dropped ? -1 : 0)".into());
    h.push("#undef readb".into());
    h.push("#define readb(a) cyfw_angelic_readb((const volatile void *)(a), __LINE__)".into());
    h.push("#undef readw".into());
    h.push("#define readw(a) cyfw_angelic_readw((const volatile void *)(a), __LINE__)".into());
    h.push("#undef readl".into());
    h.push("#define readl(a) cyfw_angelic_readl((const volatile void *)(a), __LINE__)".into());
    h.push("#undef readq".into());
    h.push("#define readq(a) cyfw_angelic_readq((const volatile void *)(a), __LINE__)".into());
    h.push("#ifndef CYFW_SLICE_FILE".into());
    h.push(format!("#define CYFW_SLICE_FILE \"{}\"", slice_path.to_string_lossy()));
    h.push("#endif".into());
    h.push("#include CYFW_SLICE_FILE".into());
    h.push(String::new());
    let mut edge_vals: Vec<u64> = vec![0, 1, 2, 3, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 255, 256, 511, 512, 1023, 1024, 4095, 4096, 65535, 65536, 0x7fffffff, 0xffffffff, 0xffffffffffffffff];
    parse_macro_edge_vals(shim_text, &mut edge_vals);
    let edge_str: Vec<String> = edge_vals.iter().map(|v| if *v > 0x7fffffff { format!("0x{:x}ULL", v) } else { v.to_string() }).collect();
    h.push(format!("static const int64_t cyfw_scalar_edges[] = {{{}}};", edge_str.join(", ")));
    h.push("static long long cyfw_parse_ll(const char *s) { long long v = 0; while (*s >= 48 && *s <= 57) { v = v * 10 + (*s - 48); s++; } return v; }".into());
    h.push("static uint64_t cyfw_rng_state = 0x9e3779b97f4a7c15ULL;".into());
    h.push("static unsigned cyfw_alloc_step = 0;".into());
    h.push("static unsigned char cyfw_pool[1u << 20];".into());
    h.push("static size_t cyfw_pool_off = 0;".into());
    h.push("static uint64_t cyfw_rnd(void) { uint64_t x = cyfw_rng_state; x ^= x << 13; x ^= x >> 7; x ^= x << 17; cyfw_rng_state = x; return x; }".into());
    h.push("static void *cyfw_pool_alloc(size_t n, int zero) { if (n > 4096) n = 4096; if (cyfw_pool_off + n + 16 > sizeof(cyfw_pool)) cyfw_pool_off = 0; unsigned char *p = cyfw_pool + cyfw_pool_off; cyfw_pool_off += (n + 15) & ~(size_t)15; if (zero) memset(p, 0, n); return p; }".into());
    h.push("static unsigned char cyfw_lazy_pool[1u << 22]; static size_t cyfw_lazy_off = 0; static unsigned cyfw_lazy_n = 0;".into());
    h.push("static void cyfw_lazy_reset(void) { cyfw_lazy_off = 0; cyfw_lazy_n = 0; }".into());
    h.push("static void *cyfw_lazy_alloc(size_t n) { if (n < 16) n = 16; n = (n + 15) & ~(size_t)15; if (cyfw_lazy_n >= 256 || cyfw_lazy_off + n > sizeof(cyfw_lazy_pool)) cyfw_lazy_reset(); unsigned char *p = cyfw_lazy_pool + cyfw_lazy_off; cyfw_lazy_off += n; cyfw_lazy_n++; memset(p, 0, n); return p; }".into());
    h.push("void *cyfw_kmalloc(size_t n) { cyfw_alloc_step++; if (cyfw_faults.alloc_fail_step && cyfw_alloc_step == cyfw_faults.alloc_fail_step) return NULL; return cyfw_pool_alloc(n, 0); }".into());
    h.push("void *cyfw_kzalloc(size_t n) { cyfw_alloc_step++; if (cyfw_faults.alloc_fail_step && cyfw_alloc_step == cyfw_faults.alloc_fail_step) return NULL; return cyfw_pool_alloc(n, 1); }".into());
    h.push("void cyfw_kfree(const void *p) { (void)p; }".into());
    h.push("static uintptr_t cyfw_dma_active[1024]; static size_t cyfw_dma_active_n = 0;".into());
    h.push("static void cyfw_dma_fail(const char *why) { extern long write(int, const void*, unsigned long); write(2, \"CYFW_INVARIANT:\", 15); for (const char *p = why; *p; p++) write(2, p, 1); write(2, \"!\", 1); __builtin_trap(); }".into());
    h.push("static void cyfw_dma_record(uintptr_t a) { for (size_t i = 0; i < cyfw_dma_active_n; i++) if (cyfw_dma_active[i] == a) cyfw_dma_fail(\"double_map\"); if (cyfw_dma_active_n < 1024) cyfw_dma_active[cyfw_dma_active_n++] = a; }".into());
    h.push("static void cyfw_dma_release(uintptr_t a) { for (size_t i = 0; i < cyfw_dma_active_n; i++) if (cyfw_dma_active[i] == a) { cyfw_dma_active[i] = cyfw_dma_active[--cyfw_dma_active_n]; return; } cyfw_dma_fail(\"double_unmap\"); }".into());
    h.push("void *cyfw_dma_alloc_coherent(size_t n, dma_addr_t *h) { void *p = cyfw_kzalloc(n); if (h) *h = (dma_addr_t)(uintptr_t)p; return p; }".into());
    h.push("void cyfw_dma_free_coherent(void *v, size_t n, dma_addr_t h) { (void)n; (void)h; cyfw_kfree(v); }".into());
    h.push("dma_addr_t cyfw_dma_map_single(void *p, size_t s) { uintptr_t a = ((uintptr_t)p ^ (uintptr_t)s) | 0x1000ULL; if (cyfw_faults.dma_reorder && cyfw_dma_active_n > 0) { return (dma_addr_t)cyfw_dma_active[cyfw_rnd() % cyfw_dma_active_n]; } cyfw_dma_record(a); return (dma_addr_t)a; }".into());
    h.push("void cyfw_dma_unmap_single(dma_addr_t a, size_t s) { (void)s; if (cyfw_faults.dma_reorder && cyfw_dma_active_n > 1) { cyfw_dma_release(cyfw_dma_active[0]); return; } cyfw_dma_release((uintptr_t)a); }".into());
    h.push("dma_addr_t cyfw_dma_map_page(size_t s) { return 0x1000ULL + (dma_addr_t)s; }".into());
    h.push("int cyfw_dma_map_sg(int n) { return n; }".into());
    h.push("void cyfw_dma_unmap_sg(int n) { (void)n; }".into());
    h.push("static const uint64_t cyfw_mmio_table[8] = {0, 1, 3, 0xffffffffULL, 0x80000000ULL, 0xffffULL, 0x100ULL, 0x5a5a5a5aULL};".into());
    h.push("static uint64_t cyfw_mmio_val(const volatile void *addr) { uintptr_t a = (uintptr_t)addr; uint64_t e = cyfw_faults.mmio_epoch++; uint64_t v = cyfw_mmio_table[(unsigned)((a ^ (e * 2654435761ULL) ^ cyfw_rnd()) & 7)]; if (cyfw_faults.mmio_stuck) v = 0x5a5a5a5aULL; if (cyfw_faults.mmio_torn) v ^= (v << 17) ^ (a & 0xff); return v; }".into());
    h.push("static uint64_t cyfw_angelic_bind(const volatile void *a, int line) { if (line >= 0 && line < 8192 && cyfw_steer_lines[line]) { cyfw_faults.mmio_epoch++; return 0ULL; } return cyfw_mmio_val(a); }".into());
    h.push("u8 cyfw_angelic_readb(const volatile void *a, int line) { return (u8)cyfw_angelic_bind(a, line); }".into());
    h.push("u16 cyfw_angelic_readw(const volatile void *a, int line) { return (u16)cyfw_angelic_bind(a, line); }".into());
    h.push("u32 cyfw_angelic_readl(const volatile void *a, int line) { return (u32)cyfw_angelic_bind(a, line); }".into());
    h.push("u64 cyfw_angelic_readq(const volatile void *a, int line) { return cyfw_angelic_bind(a, line); }".into());
    h.push("u8 cyfw_readb(const volatile void *a) { return (u8)cyfw_angelic_bind(a, 0); }".into());
    h.push("u16 cyfw_readw(const volatile void *a) { return (u16)cyfw_angelic_bind(a, 0); }".into());
    h.push("u32 cyfw_readl(const volatile void *a) { return (u32)cyfw_angelic_bind(a, 0); }".into());
    h.push("u64 cyfw_readq(const volatile void *a) { return cyfw_angelic_bind(a, 0); }".into());
    h.push("void cyfw_writeb(u8 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }".into());
    h.push("void cyfw_writew(u16 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }".into());
    h.push("void cyfw_writel(u32 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }".into());
    h.push("void cyfw_writeq(u64 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }".into());
    h.extend(stub_defs);
    h.extend(struct_code);
    h.push("static uint64_t cyfw_hash_bytes(const void *p, size_t n) { const unsigned char *b = (const unsigned char*)p; uint64_t h = 1469598103934665603ULL; for (size_t i = 0; i < n; i++) { h ^= b[i]; h *= 1099511628211ULL; } return h; }".into());
    h.push("int main(int argc, char **argv) {".into());
    h.push("  for (size_t cyfw_j = 0; cyfw_j < sizeof(cyfw_safe_area) / 8; cyfw_j++) ((uintptr_t*)cyfw_safe_area)[cyfw_j] = (uintptr_t)cyfw_safe_area;".into());
    h.push("  for (size_t cyfw_j = 0; cyfw_j < sizeof(cyfw_scratch_area) / 8; cyfw_j++) ((uintptr_t*)cyfw_scratch_area)[cyfw_j] = (uintptr_t)cyfw_scratch_area;".into());
    h.extend(main_decls);
    if minimal_it.is_none() {
        h.push("  long long start = 0, count = CYFW_INPUTS;".into());
        h.push("  if (argc > 1) start = cyfw_parse_ll(argv[1]);".into());
        h.push("  if (argc > 2) count = cyfw_parse_ll(argv[2]);".into());
    } else {
        h.push(format!("  long long start = {}, count = 1;", minimal_it.unwrap()));
    }
    h.push("  for (long long it = start; it < start + count; it++) {".into());
    h.push("    cyfw_rng_state = 0x9e3779b97f4a7c15ULL ^ (uint64_t)(it * 0x100000001b3ULL);".into());
    h.push("    if (!cyfw_rng_state) cyfw_rng_state = 1;".into());
    h.push("    cyfw_alloc_step = 0; cyfw_pool_off = 0; cyfw_dma_active_n = 0; cyfw_lazy_reset();".into());
    h.extend(reset_lines);
    h.push("    for (int cyfw_step = 0; cyfw_step < 4; cyfw_step++) {".into());
    h.push("      cyfw_alloc_step = 0; cyfw_pool_off = 0;".into());
    h.push("      memset(&cyfw_faults, 0, sizeof(cyfw_faults));".into());
    h.push("      uint64_t ft = cyfw_rnd();".into());
    h.push("      cyfw_faults.mmio_stuck = ((ft >> (cyfw_step * 2)) & 0xf) == 0;".into());
    h.push("      cyfw_faults.mmio_torn = ((ft >> (4 + cyfw_step * 2)) & 0xf0) == 0x10;".into());
    h.push("      cyfw_faults.alloc_fail_step = ((ft >> (16 + cyfw_step)) & 0x1f) == 0 ? (unsigned)((ft >> 21) % 8 + 1) : 0;".into());
    h.push("      cyfw_faults.dma_reorder = ((ft >> (24 + cyfw_step * 2)) & 0x3) == 0;".into());
    h.push("      cyfw_faults.irq_dropped = ((ft >> (32 + cyfw_step * 2)) & 0x3) == 0;".into());
    for l in &step_lines {
        if l.starts_with("  ") { h.push(format!("    {l}")); } else { h.push(l.clone()); }
    }
    let first_struct: Option<(usize, String)> = param_decls.iter().find_map(|pd| match pd {
        PDecl::StructPtr(i, s) | PDecl::StructVal(i, s) => Some((*i, s.clone())),
        _ => None,
    });
    let check_restore = first_struct.is_some() && (fn_name.contains("init") || fn_name.contains("probe"));
    if check_restore {
        let (si, ss) = first_struct.as_ref().unwrap();
        h.push(format!("      uint64_t cyfw_hash_before = cyfw_hash_bytes(cyfw_arg_{si}, sizeof(struct {ss}));"));
    }
    h.push("      size_t cyfw_dma_before = cyfw_dma_active_n;".into());
    let ret_txt = sig.ret.trim();
    let scalar_ret = !(ret_txt == "void" || ((ret_txt.contains("struct ") || ret_txt.contains("union ")) && !ret_txt.contains('*')));
    if scalar_ret {
        h.push(format!("      int64_t cyfw_ret = (int64_t)({call});"));
    } else {
        h.push(format!("      (void)({call});"));
        h.push("      int64_t cyfw_ret = 0;".into());
    }
    h.push("      (void)cyfw_ret;".into());
    if check_restore {
        let (si, ss) = first_struct.as_ref().unwrap();
        h.push(format!("      if (cyfw_ret < 0 && cyfw_hash_before != cyfw_hash_bytes(cyfw_arg_{si}, sizeof(struct {ss}))) cyfw_dma_fail(\"init_state_restore_diff\");"));
    }
    h.push("      if (cyfw_ret < 0 && cyfw_dma_active_n > cyfw_dma_before) cyfw_dma_fail(\"leaked_dma_on_error\");".into());
    h.push("    }".into());
    h.push("  }".into());
    h.push("  return 0;".into());
    h.push("}".into());
    Ok(format!("{}\n", h.join("\n")))
}

fn parse_zero_macros(shim_text: &str, slice_text: &str, override_names: &mut BTreeSet<String>) {
    for line in shim_text.lines() {
        let t = line.trim_end();
        if !t.starts_with("#define") || !t.as_bytes().get(7).map(|b| b.is_ascii_whitespace()).unwrap_or(false) { continue; }
        let rest = t[7..].trim_start();
        let Some(paren) = rest.find("(...)") else { continue; };
        let mname = rest[..paren].trim();
        if !valid_ident(mname) { continue; }
        let after = rest[paren + 5..].trim();
        if !matches!(after, "0UL" | "0" | "NULL") { continue; }
        let mut used = false;
        // struct <T> * <v> = <mname> (
        let sb = slice_text.as_bytes();
        let mut i = 0usize;
        while let Some(rel) = slice_text[i..].find("struct") {
            let st = i + rel;
            let mut j = skip_ws(sb, st + 6);
            if let Some((e, _)) = find_ident(sb, j) {
                j = skip_ws(sb, e);
                if j < sb.len() && sb[j] == b'*' {
                    j = skip_ws(sb, j + 1);
                    if let Some((e2, _)) = find_ident(sb, j) {
                        j = skip_ws(sb, e2);
                        if j < sb.len() && sb[j] == b'=' {
                            j = skip_ws(sb, j + 1);
                            if slice_text[j..].starts_with(mname) {
                                let k = skip_ws(sb, j + mname.len());
                                if k < sb.len() && sb[k] == b'(' { used = true; break; }
                            }
                        }
                    }
                }
            }
            i = st + 1;
        }
        if !used {
            // <mname>( ... ) ->
            let mut from = 0usize;
            while let Some(rel) = slice_text[from..].find(mname) {
                let st = from + rel;
                let j = skip_ws(sb, st + mname.len());
                if j < sb.len() && sb[j] == b'(' {
                    let rest2 = &slice_text[j + 1..];
                    let stop = rest2.find(';').unwrap_or(rest2.len());
                    let seg = &rest2[..stop];
                    if seg.matches(')').count() > 0 && seg.rsplit(')').next().map(|x| x.trim_start().starts_with("->")).unwrap_or(false) {
                        used = true; break;
                    }
                    // simpler: any ')' followed by optional ws then '->' before ';'
                    let rb = seg.as_bytes();
                    let mut k = 0usize;
                    while k < rb.len() {
                        if rb[k] == b')' {
                            let q = skip_ws(rb, k + 1);
                            if seg[q..].starts_with("->") { used = true; break; }
                        }
                        k += 1;
                    }
                    if used { break; }
                }
                from = st + mname.len();
            }
        }
        if !used {
            // ( struct <T> * ) <mname> (
            let mut from = 0usize;
            while let Some(rel) = slice_text[from..].find('(') {
                let st = from + rel;
                let mut j = skip_ws(sb, st + 1);
                if slice_text[j..].starts_with("struct") {
                    j = skip_ws(sb, j + 6);
                    if let Some((e, _)) = find_ident(sb, j) {
                        j = skip_ws(sb, e);
                        if j < sb.len() && sb[j] == b'*' {
                            j = skip_ws(sb, j + 1);
                            if j < sb.len() && sb[j] == b')' {
                                j = skip_ws(sb, j + 1);
                                if slice_text[j..].starts_with(mname) {
                                    let k = skip_ws(sb, j + mname.len());
                                    if k < sb.len() && sb[k] == b'(' { used = true; break; }
                                }
                            }
                        }
                    }
                }
                from = st + 1;
            }
        }
        if used { override_names.insert(mname.to_string()); }
    }
}

fn parse_macro_edge_vals(shim_text: &str, edge_vals: &mut Vec<u64>) {
    for line in shim_text.lines() {
        let t = line.trim_end();
        if !t.starts_with("#define") || !t.as_bytes().get(7).map(|b| b.is_ascii_whitespace()).unwrap_or(false) { continue; }
        let rest = t[7..].trim_start();
        let Some(ws) = rest.find(char::is_whitespace) else { continue; };
        let name = &rest[..ws];
        if !valid_ident(name) { continue; }
        let val = rest[ws..].trim();
        let digits = if let Some(d) = val.strip_suffix("UL") { d } else if let Some(d) = val.strip_suffix("U") { d } else { continue; };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) { continue; }
        if let Ok(v) = digits.parse::<u64>() {
            if v > 0 && v <= u64::MAX && !edge_vals.contains(&v) { edge_vals.push(v); }
        }
    }
}

// ---------------------------------------------------------------- manifests + run

fn parse_slice_manifests(root: &Path) -> Vec<(String, J)> {
    let mut out = Vec::new();
    let dir = root.join("manifests");
    let Ok(rd) = fs::read_dir(&dir) else { return out; };
    let mut names: Vec<String> = rd.flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
    names.sort();
    for name in names {
        let Some(stem) = name.strip_suffix(".slice.json") else { continue; };
        let parts: Vec<&str> = stem.rsplitn(3, '_').collect();
        if parts.len() != 3 { continue; }
        let (hex, digits, rest) = (parts[0], parts[1], parts[2]);
        if rest.is_empty()
            || !rest.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            || digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit())
            || hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            continue;
        }
        let path = dir.join(&name);
        if let Ok(txt) = fs::read_to_string(&path) {
            if let Ok(v) = parse_json(&txt) { out.push((stem.to_string(), v)); }
        }
    }
    out
}

#[derive(Clone)]
struct Bucket { source_line: Option<i64>, sanitizer_kind: String, branch_path_hash: String, seed: i64 }

#[derive(Clone)]
struct SliceRes {
    case_id: String,
    function: String,
    slice: String,
    compile_ok: bool,
    harness_compile_ok: bool,
    inputs_target: i64,
    inputs_executed: i64,
    sequences_target: i64,
    sequences_executed: i64,
    steps_per_sequence: i64,
    status: String,
    diagnostic: String,
    sanitizer_stderr: String,
    wall_seconds: f64,
    reproduced_fail_iter: Option<i64>,
    fault_model: Vec<String>,
    invariant_checks: Vec<String>,
    anti_frame_file: String,
    lazy_init_depth: i64,
    angelic_stubs: String,
    crash_buckets: Vec<Bucket>,
    witness_files: Vec<String>,
    discarded_precondition_traps: i64,
}

impl SliceRes {
    fn new(case_id: &str, function: &str, slice: &str, inputs: i64) -> Self {
        Self {
            case_id: case_id.to_string(),
            function: function.to_string(), slice: slice.to_string(), compile_ok: false,
            harness_compile_ok: false, inputs_target: inputs, inputs_executed: 0,
            sequences_target: inputs, sequences_executed: 0, steps_per_sequence: 4,
            status: "blocked".into(), diagnostic: String::new(), sanitizer_stderr: String::new(),
            wall_seconds: 0.0, reproduced_fail_iter: None,
            fault_model: vec!["torn_mmio_read".into(), "stuck_poll_bit".into(), "alloc_fail_step".into(), "dma_reorder".into(), "irq_dropped".into()],
            invariant_checks: vec!["asan_ubsan".into(), "dma_double_unmap".into(), "leaked_dma_on_error".into(),
                "init_state_restore".into(), "boundary_biased_indices".into(), "oracle_return_writes".into()],
            anti_frame_file: String::new(), lazy_init_depth: 3,
            angelic_stubs: "demand_driven_on_read_and_alloc".into(),
            crash_buckets: Vec::new(), witness_files: Vec::new(), discarded_precondition_traps: 0,
        }
    }
    fn to_json(&self) -> J {
        J::Obj(vec![
            ("function".into(), J::Str(self.function.clone())),
            ("slice".into(), J::Str(self.slice.clone())),
            ("compile_ok".into(), J::Bool(self.compile_ok)),
            ("harness_compile_ok".into(), J::Bool(self.harness_compile_ok)),
            ("inputs_target".into(), J::Int(self.inputs_target)),
            ("inputs_executed".into(), J::Int(self.inputs_executed)),
            ("sequences_target".into(), J::Int(self.sequences_target)),
            ("sequences_executed".into(), J::Int(self.sequences_executed)),
            ("steps_per_sequence".into(), J::Int(self.steps_per_sequence)),
            ("status".into(), J::Str(self.status.clone())),
            ("diagnostic".into(), J::Str(self.diagnostic.clone())),
            ("sanitizer_stderr".into(), J::Str(self.sanitizer_stderr.clone())),
            ("wall_seconds".into(), J::Float(round3(self.wall_seconds))),
            ("reproduced_fail_iter".into(), self.reproduced_fail_iter.map(J::Int).unwrap_or(J::Null)),
            ("fault_model".into(), J::Arr(self.fault_model.iter().cloned().map(J::Str).collect())),
            ("invariant_checks".into(), J::Arr(self.invariant_checks.iter().cloned().map(J::Str).collect())),
            ("anti_frame_file".into(), J::Str(self.anti_frame_file.clone())),
            ("lazy_init_depth".into(), J::Int(self.lazy_init_depth)),
            ("angelic_stubs".into(), J::Str(self.angelic_stubs.clone())),
            ("crash_buckets".into(), J::Arr(self.crash_buckets.iter().map(|b| J::Obj(vec![
                ("source_line".into(), b.source_line.map(J::Int).unwrap_or(J::Null)),
                ("sanitizer_kind".into(), J::Str(b.sanitizer_kind.clone())),
                ("branch_path_hash".into(), J::Str(b.branch_path_hash.clone())),
                ("seed".into(), J::Int(b.seed)),
                ("bucket_key".into(), J::Str(format!("{}|{}|{}|{}|{}", self.case_id, self.function, b.source_line.map(|x| x.to_string()).unwrap_or("None".into()), b.sanitizer_kind, b.branch_path_hash))),
            ])).collect())),
            ("witness_files".into(), J::Arr(self.witness_files.iter().cloned().map(J::Str).collect())),
            ("discarded_precondition_traps".into(), J::Int(self.discarded_precondition_traps)),
        ])
    }
}

fn run_slice(tool_root: &Path, obj_root: &Path, case: &str, fmeta: &J, inputs: i64) -> SliceRes {
    let fn_name = fmeta.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let slice_path = tool_root.join("slices").join(case).join(format!("{fn_name}.c"));
    let shim_path = tool_root.join("shims").join("slices").join(case).join(format!("{fn_name}_shim.h"));
    let t0 = Instant::now();
    let slice_rel = rel_to_root(&slice_path, tool_root);
    let mut res = SliceRes::new(case, &fn_name, &slice_rel, inputs);
    if fmeta.get("compile_ok").and_then(|x| x.as_bool()) != Some(true) {
        res.diagnostic = fmeta.get("error").and_then(|x| x.as_str()).unwrap_or("slice compile blocked").to_string();
        res.wall_seconds = round3(t0.elapsed().as_secs_f64());
        return res;
    }
    res.compile_ok = true;
    let sig = match ast_signature(tool_root, case, &fn_name, &slice_path) {
        Ok(s) => s,
        Err(e) => {
            res.diagnostic = format!("signature_extract_failed:{e}");
            res.wall_seconds = round3(t0.elapsed().as_secs_f64());
            return res;
        }
    };
    let shim_text = match fs::read_to_string(&shim_path) { Ok(s) => s, Err(e) => {
        res.diagnostic = format!("signature_extract_failed:{e}");
        res.wall_seconds = round3(t0.elapsed().as_secs_f64());
        return res;
    }};
    let slice_text = match fs::read_to_string(&slice_path) { Ok(s) => s, Err(e) => {
        res.diagnostic = format!("signature_extract_failed:{e}");
        res.wall_seconds = round3(t0.elapsed().as_secs_f64());
        return res;
    }};
    let anti = build_antiframe(tool_root, case, &fn_name, &sig, &shim_text, &slice_text);
    res.anti_frame_file = format!("antiframes/{case}/{fn_name}.json");
    res.lazy_init_depth = 3;
    res.angelic_stubs = "demand_driven_on_read_and_alloc".into();
    res.crash_buckets.clear();
    res.witness_files.clear();
    res.discarded_precondition_traps = 0;
    let harness = match make_harness(tool_root, case, &fn_name, &sig, &shim_text, &slice_path, inputs, None, Some(&anti)) {
        Ok(h) => h,
        Err(e) => {
            res.diagnostic = format!("harness_gen_failed:{e}");
            res.wall_seconds = round3(t0.elapsed().as_secs_f64());
            return res;
        }
    };
    let hdir = obj_root.join("build").join("slicefuzz").join(case).join(&fn_name);
    let _ = fs::create_dir_all(&hdir);
    let hpath = hdir.join("harness.c");
    let binp = hdir.join("harness");
    let _ = fs::write(&hpath, &harness);
    let mut cmd = Command::new("clang");
    cmd.args(["-std=gnu11", "-fsanitize=address,undefined", "-fno-sanitize=builtin", "-fno-omit-frame-pointer",
        "-w", "-Wno-error=int-conversion", "-Wno-error=incompatible-function-pointer-types",
        "-Wno-error=incompatible-pointer-types", "-Wno-error=return-type",
        &format!("-DCYFW_INPUTS={inputs}"),
        "-I", &tool_root.join("shims").join("slices").join(case).to_string_lossy(),
        "-I", &tool_root.join("shims").join("generated").join(case).join("inc").to_string_lossy(),
        &hpath.to_string_lossy(), "-o", &binp.to_string_lossy()]);
    let cp = run_proc(cmd, Duration::from_secs(60), &[]);
    if cp.timed_out || cp.spawn_err.is_some() || !cp.success {
        let se = lossy(&cp.stderr);
        let e = se.lines().find(|l| l.contains("error:")).map(|s| s.to_string()).unwrap_or_else(|| suffix_chars(&se, 300));
        res.diagnostic = format!("harness_compile_error:{}", prefix_chars(&e, 500));
        res.wall_seconds = round3(t0.elapsed().as_secs_f64());
        return res;
    }
    res.harness_compile_ok = true;
    let envs = [("ASAN_OPTIONS", "detect_leaks=0:abort_on_error=1:symbolize=0"),
        ("UBSAN_OPTIONS", "halt_on_error=1:print_stacktrace=0")];
    let run_once = |start: i64, count: i64, timeout: Duration| -> ProcOut {
        let mut c = Command::new(&binp);
        c.args([&start.to_string(), &count.to_string()]);
        run_proc(c, timeout, &envs)
    };
    let rp = run_once(0, inputs, Duration::from_secs(35));
    res.wall_seconds = round3(t0.elapsed().as_secs_f64());
    if rp.timed_out {
        res.status = "fail_timeout".into();
        res.diagnostic = format!("fuzz_timeout_after_{inputs}_inputs");
        res.wall_seconds = round3(t0.elapsed().as_secs_f64());
        return res;
    }
    if rp.success && rp.spawn_err.is_none() {
        res.status = "pass".into();
        res.inputs_executed = inputs;
        res.sequences_executed = inputs;
        res.diagnostic.clear();
    } else {
        res.status = "fail_sanitizer".into();
        let errtext = format!("{}{}", lossy(&rp.stderr), lossy(&rp.stdout));
        res.diagnostic = "sanitizer_or_crash_exit".into();
        res.sanitizer_stderr = suffix_chars(&errtext, 2000);
        let fails = |start: i64, count: i64, timeout: Duration| -> bool {
            let r = run_once(start, count, timeout);
            r.timed_out || r.spawn_err.is_some() || !r.success
        };
        let mut fail_it: Option<i64> = None;
        let (mut lo, mut hi) = (0i64, inputs);
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            if fails(lo, mid - lo, Duration::from_secs(5)) { hi = mid; } else { lo = mid; }
        }
        if fails(lo, 1, Duration::from_secs(5)) { fail_it = Some(lo); }
        res.reproduced_fail_iter = fail_it;
        let mut seen_buckets: HashSet<(Option<i64>, String, String)> = HashSet::new();
        let mut buckets: Vec<Bucket> = Vec::new();
        if let Some(fit) = fail_it {
            let (line0, kind0) = parse_crash_bucket(&errtext, "");
            let bh0 = branch_path_hash(tool_root, case, &fn_name, line0, &kind0, &errtext, fit);
            seen_buckets.insert((line0, kind0.clone(), bh0.clone()));
            buckets.push(Bucket { source_line: line0, sanitizer_kind: kind0, branch_path_hash: bh0, seed: fit });
            let windows = 8i64;
            let win = (inputs / 16).clamp(64, 1024);
            for w in 1..=windows {
                if buckets.len() >= 6 { break; }
                let mut wstart = (inputs * w) / (windows + 1);
                if wstart + win > inputs { wstart = (inputs - win).max(0); }
                let wr = run_once(wstart, win, Duration::from_secs(4));
                if wr.timed_out { continue; }
                if wr.success && wr.spawn_err.is_none() { continue; }
                let werr = format!("{}{}", lossy(&wr.stderr), lossy(&wr.stdout));
                let (wline, wkind) = parse_crash_bucket(&werr, "");
                let (mut lo2, mut hi2) = (wstart, wstart + win);
                while lo2 + 1 < hi2 {
                    let mid = (lo2 + hi2) / 2;
                    if fails(lo2, mid - lo2, Duration::from_secs(5)) { hi2 = mid; } else { lo2 = mid; }
                }
                let wseed = if fails(lo2, 1, Duration::from_secs(5)) { lo2 } else { wstart };
                let wbh = branch_path_hash(tool_root, case, &fn_name, wline, &wkind, &werr, wseed);
                let wkey = (wline, wkind.clone(), wbh.clone());
                if seen_buckets.contains(&wkey) { continue; }
                seen_buckets.insert(wkey);
                buckets.push(Bucket { source_line: wline, sanitizer_kind: wkind, branch_path_hash: wbh, seed: wseed });
            }
            res.crash_buckets = buckets.clone();
            let rdir = tool_root.join("repros").join(case);
            let _ = fs::create_dir_all(&rdir);
            for (bi, b) in buckets.iter().enumerate() {
                let (wf, discarded) = write_witness(tool_root, case, &fn_name, &anti, b.source_line, &b.sanitizer_kind, b.seed, bi, &b.branch_path_hash);
                res.witness_files.push(wf);
                if discarded { res.discarded_precondition_traps += 1; }
                let suffix = if bi == 0 { String::new() } else { format!("__bucket{bi}") };
                let min_harness = make_harness(tool_root, case, &fn_name, &sig, &shim_text, &slice_path, inputs, Some(b.seed), Some(&anti)).unwrap_or_default();
                let _ = fs::write(rdir.join(format!("repro_{fn_name}{suffix}.c")), min_harness);
            }
            res.inputs_executed = fit + 1;
            res.sequences_executed = fit + 1;
        } else {
            res.inputs_executed = 0;
            res.sequences_executed = 0;
            let rdir = tool_root.join("repros").join(case);
            let _ = fs::create_dir_all(&rdir);
            let _ = fs::write(rdir.join(format!("repro_{fn_name}.c")), &harness);
        }
    }
    res
}

fn parse_args() -> Result<(PathBuf, Option<String>, i64, Option<String>, Option<String>, usize), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut root: Option<String> = None;
    let mut deny: Option<String> = None;
    let mut inputs: i64 = 100000;
    let mut case: Option<String> = None;
    let mut slice: Option<String> = None;
    let mut jobs: Option<usize> = None;
    let mut i = 0usize;
    while i < args.len() {
        let a = &args[i];
        let (flag, inline) = if let Some(eq) = a.find('=') { (&a[..eq], Some(a[eq + 1..].to_string())) } else { (a.as_str(), None) };
        let next_val = |i: &mut usize, inline: &Option<String>| -> Result<String, String> {
            if let Some(v) = inline { return Ok(v.clone()); }
            *i += 1;
            args.get(*i).cloned().ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag {
            "--root" => root = Some(next_val(&mut i, &inline)?),
            "--deny-read" => deny = Some(next_val(&mut i, &inline)?),
            "--inputs" => inputs = next_val(&mut i, &inline)?.parse().map_err(|_| "bad --inputs".to_string())?,
            "--case" => case = Some(next_val(&mut i, &inline)?),
            "--slice" => slice = Some(next_val(&mut i, &inline)?),
            "--jobs" => jobs = Some(next_val(&mut i, &inline)?.parse().map_err(|_| "bad --jobs".to_string())?),
            _ => return Err(format!("unrecognized argument: {a}")),
        }
        i += 1;
    }
    let tool_root = env::current_exe().ok()
        .and_then(|p| p.parent().map(|x| x.to_path_buf()))
        .and_then(|p| p.parent().map(|x| x.to_path_buf()))
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let root_str = root.unwrap_or_else(|| tool_root.to_string_lossy().to_string());
    let root = fs::canonicalize(&root_str).unwrap_or_else(|_| {
        if Path::new(&root_str).is_absolute() { PathBuf::from(&root_str) }
        else { env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(&root_str) }
    });
    let j = jobs.unwrap_or_else(|| {
        let n = thread::available_parallelism().map(|x| x.get()).unwrap_or(4);
        n.min(8)
    });
    Ok((root, deny, inputs, case, slice, j))
}

fn main() {
    let (root, deny_arg, inputs, case_filter, slice_filter, jobs) = match parse_args() {
        Ok(x) => x,
        Err(e) => { eprintln!("cy_fw_fuzz: {e}"); std::process::exit(2); }
    };
    let tool_root = env::current_exe().ok()
        .and_then(|p| p.parent().map(|x| x.to_path_buf()))
        .and_then(|p| p.parent().map(|x| x.to_path_buf()))
        .unwrap_or_else(|| root.clone());
    let deny = PathBuf::from(deny_arg.unwrap_or_else(|| root.join("ground_truth").to_string_lossy().to_string()));
    let mut readable = false;
    if deny.is_file() {
        readable = true;
    } else if deny.is_dir() {
        if let Ok(mut rd) = fs::read_dir(&deny) {
            if rd.next().is_some() { readable = true; }
        }
    }
    if readable {
        eprintln!("✗ cy_fw_fuzz: --deny-read target is readable: {}", deny.to_string_lossy());
        std::process::exit(1);
    }
    eprintln!("cy_fw_fuzz: deny-read enforced (unreadable: {})", deny.to_string_lossy());
    let _ = fs::create_dir_all(root.join("results"));
    let _ = fs::create_dir_all(root.join("build").join("slicefuzz"));
    let mut all_cases: Vec<(String, Vec<SliceRes>)> = Vec::new();
    let mut total_compiled: i64 = 0;
    let mut total_pass: i64 = 0;
    let mut total_inputs: i64 = 0;
    for (case, d) in parse_slice_manifests(&tool_root) {
        if let Some(cf) = &case_filter { if &case != cf { continue; } }
        let functions = d.get("functions").and_then(|x| x.as_arr()).map(|a| a.to_vec()).unwrap_or_default();
        let mut todo: Vec<J> = Vec::new();
        for fm in &functions {
            if fm.get("compile_ok").and_then(|x| x.as_bool()) == Some(true) { total_compiled += 1; }
            if let Some(sf) = &slice_filter {
                if fm.get("name").and_then(|x| x.as_str()) != Some(sf.as_str()) { continue; }
            }
            todo.push(fm.clone());
        }
        let results: Vec<SliceRes> = if jobs > 1 && todo.len() > 1 {
            let q = Arc::new(Mutex::new(VecDeque::from(todo.iter().cloned().enumerate().collect::<Vec<_>>())));
            let out: Arc<Mutex<Vec<Option<SliceRes>>>> = Arc::new(Mutex::new(vec![None; todo.len()]));
            let mut handles = Vec::new();
            for _ in 0..jobs.min(todo.len()) {
                let q = Arc::clone(&q);
                let out = Arc::clone(&out);
                let root = root.clone();
                let tool_root = tool_root.clone();
                let case = case.clone();
                handles.push(thread::spawn(move || loop {
                    let item = { q.lock().unwrap().pop_front() };
                    let Some((idx, fm)) = item else { break; };
                    let r = run_slice(&tool_root, &root, &case, &fm, inputs);
                    out.lock().unwrap()[idx] = Some(r);
                }));
            }
            for h in handles { let _ = h.join(); }
            let vals: Vec<SliceRes> = out.lock().unwrap().iter().map(|x| x.clone().unwrap_or_else(|| SliceRes::new(&case, "", "", inputs))).collect();
            vals
        } else {
            todo.iter().map(|fm| run_slice(&tool_root, &root, &case, fm, inputs)).collect()
        };
        let mut rows: Vec<SliceRes> = Vec::new();
        for (fm, r) in todo.iter().zip(results.iter()) {
            let fname = fm.get("name").and_then(|x| x.as_str()).unwrap_or("");
            if r.status == "pass" { total_pass += 1; }
            total_inputs += r.inputs_executed;
            eprintln!("fuzz {} {} status={} inputs={} diag={}", case, fname, r.status, r.inputs_executed, prefix_chars(&r.diagnostic, 120));
            rows.push(r.clone());
        }
        let compiled_slices = rows.iter().filter(|r| r.compile_ok).count();
        all_cases.push((case.clone(), rows.clone()));
        if let Some(sf) = &slice_filter {
            let arr = J::Arr(rows.iter().map(|r| r.to_json()).collect());
            let _ = fs::write(root.join("build").join("slicefuzz").join(format!("{case}_{sf}.fuzz.json")), dump_json(&arr));
            continue;
        }
        let sel = d.get("selected_functions").and_then(|x| x.as_i64()).unwrap_or(functions.len() as i64);
        let report = J::Obj(vec![
            ("schema".into(), J::Str("cyfw.fuzz/5".into())),
            ("case_id".into(), J::Str(case.clone())),
            ("slices_selected".into(), J::Int(sel)),
            ("slices_compiled".into(), J::Int(compiled_slices as i64)),
            ("slices_fuzz_pass".into(), J::Int(rows.iter().filter(|r| r.status == "pass").count() as i64)),
            ("slices_fuzz_fail".into(), J::Int(rows.iter().filter(|r| r.status.starts_with("fail")).count() as i64)),
            ("inputs_target".into(), J::Int(inputs * compiled_slices as i64)),
            ("inputs_executed".into(), J::Int(rows.iter().map(|r| r.inputs_executed).sum())),
            ("sequences_target".into(), J::Int(inputs * compiled_slices as i64)),
            ("sequences_executed".into(), J::Int(rows.iter().map(|r| r.sequences_executed).sum())),
            ("steps_per_sequence".into(), J::Int(4)),
            ("deny_read".into(), J::Str(deny.to_string_lossy().to_string())),
            ("deny_read_enforced".into(), J::Bool(true)),
            ("sanitizers".into(), J::Arr(vec![J::Str("address".into()), J::Str("undefined".into())])),
            ("fault_model".into(), J::Arr(vec![J::Str("torn_mmio_read".into()), J::Str("stuck_poll_bit".into()), J::Str("alloc_fail_step".into()), J::Str("dma_reorder".into()), J::Str("irq_dropped".into())])),
            ("invariant_checks".into(), J::Arr(vec!["asan_ubsan", "dma_double_unmap", "leaked_dma_on_error",
                "init_state_restore", "boundary_biased_indices", "oracle_return_writes"].iter().map(|s| J::Str(s.to_string())).collect())),
            ("anti_frame_analysis".into(), J::Str("intra_slice_bia_bduction_anti_frame".into())),
            ("lazy_init_depth".into(), J::Int(3)),
            ("angelic_on_read_stubs".into(), J::Bool(true)),
            ("incorrectness_witnesses".into(), J::Int(rows.iter().map(|r| r.witness_files.len() as i64).sum())),
            ("crash_buckets".into(), J::Int(rows.iter().map(|r| r.crash_buckets.len() as i64).sum())),
            ("slices".into(), J::Arr(rows.iter().map(|r| r.to_json()).collect())),
            ("wall_seconds".into(), J::Float(round3(rows.iter().map(|r| r.wall_seconds).sum()))),
        ]);
        let _ = fs::write(root.join("results").join(format!("{case}.fuzz.json")), dump_json(&report));
    }
    if slice_filter.is_none() && case_filter.is_none() {
        let anti_specs = all_cases.iter().map(|(_, rows)| rows.iter().filter(|r| !r.anti_frame_file.is_empty()).count() as i64).sum::<i64>();
        let crash_buckets = all_cases.iter().map(|(_, rows)| rows.iter().map(|r| r.crash_buckets.len() as i64).sum::<i64>()).sum::<i64>();
        let witnesses = all_cases.iter().map(|(_, rows)| rows.iter().map(|r| r.witness_files.len() as i64).sum::<i64>()).sum::<i64>();
        let discarded = all_cases.iter().map(|(_, rows)| rows.iter().map(|r| r.discarded_precondition_traps).sum::<i64>()).sum::<i64>();
        let summary = J::Obj(vec![
            ("schema".into(), J::Str("cyfw.fuzz_summary/4".into())),
            ("cases".into(), J::Int(all_cases.len() as i64)),
            ("compilable_slices".into(), J::Int(total_compiled)),
            ("slices_fuzz_pass".into(), J::Int(total_pass)),
            ("inputs_target_per_slice".into(), J::Int(inputs)),
            ("inputs_executed".into(), J::Int(total_inputs)),
            ("sequences_target_per_slice".into(), J::Int(inputs)),
            ("sequences_executed".into(), J::Int(total_inputs)),
            ("steps_per_sequence".into(), J::Int(4)),
            ("anti_frame_specs".into(), J::Int(anti_specs)),
            ("lazy_init_depth".into(), J::Int(3)),
            ("angelic_on_read_stubs".into(), J::Bool(true)),
            ("crash_buckets".into(), J::Int(crash_buckets)),
            ("incorrectness_witnesses".into(), J::Int(witnesses)),
            ("discarded_precondition_traps".into(), J::Int(discarded)),
            ("deny_read_enforced".into(), J::Bool(true)),
        ]);
        let _ = fs::write(root.join("manifests").join("fuzz_summary.json"), dump_json(&summary));
        eprintln!("cy_fw_fuzz complete: compilable={} pass={} inputs_executed={}", total_compiled, total_pass, total_inputs);
    }
}
