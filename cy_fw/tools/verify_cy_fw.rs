//! Offline audit for cy-fw (make verify_cy_fw), schema v2.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const SANDBOX: &str = "/usr/bin/sandbox-exec";
const NO_NET: &str = "(version 1)(allow default)(deny network*)";

fn fail(msg: impl AsRef<str>) -> ! {
    eprintln!("✗ {}", msg.as_ref());
    std::process::exit(1);
}

fn sha256(data: &[u8]) -> String {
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
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d) = (h[0], h[1], h[2], h[3]);
        let (mut e, mut f, mut g, mut hh) = (h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter().map(|x| format!("{:08x}", x)).collect()
}

fn sha_file(p: &Path) -> Result<String, String> {
    let b = fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(sha256(&b))
}

#[derive(Clone, Debug)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

struct JParser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> JParser<'a> {
    fn skip_ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }
    fn parse(&mut self) -> Result<Json, String> {
        let v = self.value()?;
        self.skip_ws();
        if self.i != self.b.len() {
            return Err(format!("trailing JSON at byte {}", self.i));
        }
        Ok(v)
    }
    fn value(&mut self) -> Result<Json, String> {
        self.skip_ws();
        let b = *self.b.get(self.i).ok_or("unexpected end of JSON")?;
        match b {
            b'{' => {
                self.i += 1;
                let mut m = BTreeMap::new();
                self.skip_ws();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Json::Obj(m));
                }
                loop {
                    self.skip_ws();
                    if self.b.get(self.i) != Some(&b'"') {
                        return Err("JSON object key must be a string".into());
                    }
                    let k = self.string()?;
                    self.skip_ws();
                    if self.b.get(self.i) != Some(&b':') {
                        return Err("JSON object missing ':'".into());
                    }
                    self.i += 1;
                    let v = self.value()?;
                    m.insert(k, v);
                    self.skip_ws();
                    match self.b.get(self.i) {
                        Some(b',') => {
                            self.i += 1;
                        }
                        Some(b'}') => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err("JSON object missing ',' or '}'".into()),
                    }
                }
                Ok(Json::Obj(m))
            }
            b'[' => {
                self.i += 1;
                let mut a = Vec::new();
                self.skip_ws();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Json::Arr(a));
                }
                loop {
                    a.push(self.value()?);
                    self.skip_ws();
                    match self.b.get(self.i) {
                        Some(b',') => {
                            self.i += 1;
                        }
                        Some(b']') => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err("JSON array missing ',' or ']'".into()),
                    }
                }
                Ok(Json::Arr(a))
            }
            b'"' => Ok(Json::Str(self.string()?)),
            b't' => {
                if self.b[self.i..].starts_with(b"true") {
                    self.i += 4;
                    Ok(Json::Bool(true))
                } else {
                    Err("invalid JSON literal".into())
                }
            }
            b'f' => {
                if self.b[self.i..].starts_with(b"false") {
                    self.i += 5;
                    Ok(Json::Bool(false))
                } else {
                    Err("invalid JSON literal".into())
                }
            }
            b'n' => {
                if self.b[self.i..].starts_with(b"null") {
                    self.i += 4;
                    Ok(Json::Null)
                } else {
                    Err("invalid JSON literal".into())
                }
            }
            b'-' | b'0'..=b'9' => {
                let st = self.i;
                while self.i < self.b.len()
                    && matches!(
                        self.b[self.i],
                        b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
                    )
                {
                    self.i += 1;
                }
                let s = std::str::from_utf8(&self.b[st..self.i]).map_err(|e| e.to_string())?;
                let n: f64 = s.parse().map_err(|_| format!("invalid JSON number {s}"))?;
                Ok(Json::Num(n))
            }
            _ => Err(format!("invalid JSON byte at {}", self.i)),
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        if self.i + 4 > self.b.len() {
            return Err("short JSON unicode escape".into());
        }
        let s = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|e| e.to_string())?;
        self.i += 4;
        u32::from_str_radix(s, 16).map_err(|_| "invalid JSON unicode escape".into())
    }
    fn string(&mut self) -> Result<String, String> {
        if self.b.get(self.i) != Some(&b'"') {
            return Err("JSON string expected".into());
        }
        self.i += 1;
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            if c == b'"' {
                return Ok(out);
            }
            if c == b'\\' {
                let e = *self.b.get(self.i).ok_or("short JSON escape")?;
                self.i += 1;
                match e {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let u = self.hex4()?;
                        if (0xd800..=0xdbff).contains(&u) {
                            if self.b.get(self.i) == Some(&b'\\')
                                && self.b.get(self.i + 1) == Some(&b'u')
                            {
                                self.i += 2;
                                let lo = self.hex4()?;
                                let cp = 0x10000 + ((u - 0xd800) << 10) + (lo - 0xdc00);
                                if let Some(ch) = char::from_u32(cp) {
                                    out.push(ch);
                                }
                            }
                        } else if let Some(ch) = char::from_u32(u) {
                            out.push(ch);
                        }
                    }
                    _ => return Err("invalid JSON escape".into()),
                }
            } else {
                let start = self.i - 1;
                while self.i < self.b.len()
                    && self.b[self.i] != b'"'
                    && self.b[self.i] != b'\\'
                {
                    self.i += 1;
                }
                let s = std::str::from_utf8(&self.b[start..self.i]).map_err(|e| e.to_string())?;
                out.push_str(s);
            }
        }
        Err("unterminated JSON string".into())
    }
}

fn parse_json(s: &str) -> Result<Json, String> {
    let mut p = JParser {
        b: s.as_bytes(),
        i: 0,
    };
    p.parse()
}

fn load_json(p: &Path) -> Json {
    let s = match fs::read_to_string(p) {
        Ok(s) => s,
        Err(e) => fail(format!("{}: {e}", p.display())),
    };
    match parse_json(&s) {
        Ok(j) => j,
        Err(e) => fail(format!("{}: {e}", p.display())),
    }
}

fn jget<'a>(j: &'a Json, k: &str) -> Option<&'a Json> {
    if let Json::Obj(m) = j {
        m.get(k)
    } else {
        None
    }
}

fn jstr(j: &Json) -> Option<&str> {
    if let Json::Str(s) = j {
        Some(s.as_str())
    } else {
        None
    }
}

fn jbool(j: &Json) -> Option<bool> {
    if let Json::Bool(b) = j {
        Some(*b)
    } else {
        None
    }
}

fn jnum(j: &Json) -> Option<f64> {
    if let Json::Num(n) = j {
        Some(*n)
    } else {
        None
    }
}

fn jint(j: &Json) -> Option<i64> {
    if let Json::Num(n) = j {
        if n.fract() == 0.0 {
            return Some(*n as i64);
        }
    }
    None
}

fn jarr(j: &Json) -> Option<&[Json]> {
    if let Json::Arr(a) = j {
        Some(a.as_slice())
    } else {
        None
    }
}

fn jint_field(j: &Json, k: &str, default: i64) -> i64 {
    jget(j, k).and_then(jint).unwrap_or(default)
}

fn jbool_field(j: &Json, k: &str, default: bool) -> bool {
    jget(j, k).and_then(jbool).unwrap_or(default)
}

fn jstr_field<'a>(j: &'a Json, k: &str, default: &'a str) -> &'a str {
    jget(j, k).and_then(jstr).unwrap_or(default)
}

fn canon_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

/// Canonical sorted JSON for the string maps and arrays used here.
fn canon_dumps(j: &Json) -> String {
    match j {
        Json::Null => "null".into(),
        Json::Bool(b) => if *b { "true" } else { "false" }.into(),
        Json::Num(n) => {
            if n.fract() == 0.0 {
                format!("{:.0}", n)
            } else {
                format!("{}", n)
            }
        }
        Json::Str(s) => format!("\"{}\"", canon_escape(s)),
        Json::Arr(a) => format!(
            "[{}]",
            a.iter().map(canon_dumps).collect::<Vec<_>>().join(", ")
        ),
        Json::Obj(m) => format!(
            "{{{}}}",
            m.iter()
                .map(|(k, v)| format!("\"{}\": {}", canon_escape(k), canon_dumps(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn set_strings(j: Option<&Json>) -> BTreeSet<String> {
    let mut s = BTreeSet::new();
    if let Some(Json::Arr(a)) = j {
        for v in a {
            if let Some(x) = jstr(v) {
                s.insert(x.to_string());
            }
        }
    }
    s
}

fn run_timeout(cmd: &mut Command, timeout: Duration) -> Option<(i32, String, String)> {
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let so = child.stdout.take()?;
    let se = child.stderr.take()?;
    let t1 = thread::spawn(move || {
        let mut v = Vec::new();
        let mut r = std::io::BufReader::new(so);
        let _ = r.read_to_end(&mut v);
        v
    });
    let t2 = thread::spawn(move || {
        let mut v = Vec::new();
        let mut r = std::io::BufReader::new(se);
        let _ = r.read_to_end(&mut v);
        v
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
                thread::sleep(Duration::from_millis(5));
            }
            Err(_) => break,
        }
    }
    let out = t1.join().unwrap_or_default();
    let err = t2.join().unwrap_or_default();
    let st = status?;
    Some((
        st.code().unwrap_or(-1),
        String::from_utf8_lossy(&out).to_string(),
        String::from_utf8_lossy(&err).to_string(),
    ))
}

fn root_of_exe() -> PathBuf {
    if let Ok(r) = env::var("CY_FW_ROOT") {
        return PathBuf::from(r);
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(build) = exe.parent() {
            if let Some(root) = build.parent() {
                if root.join("manifests").is_dir() {
                    return root.to_path_buf();
                }
            }
        }
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn lifted_count(root: &Path, cid: &str) -> i64 {
    let p = root.join("manifests").join(format!("{cid}.lift.json"));
    let d = load_json(&p);
    let a = jget(&d, "lifted_functions")
        .and_then(jarr)
        .unwrap_or_else(|| fail(format!("missing lifted_functions in {}", p.display())));
    a.len() as i64
}

struct RepJob {
    cid: String,
    rp: PathBuf,
    rp_stem: String,
    prefix_slice: PathBuf,
    prefix_shim: PathBuf,
    fixed_slice: PathBuf,
    fixed_shim: PathBuf,
    fixed_dir: PathBuf,
}

fn collect_files(base: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(base) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_files(&p, out);
        } else if p.is_file() {
            out.push(p);
        }
    }
}

fn verify_score_fixed_manifest(root: &Path, sealed: &BTreeMap<String, Json>) {
    let rel_man = "manifests/score_fixed.sha256.json";
    if !sealed.contains_key(rel_man) {
        fail(format!("✗ score_fixed manifest is not in the bundle seal: {rel_man}"));
    }
    let man = load_json(&root.join(rel_man));
    if jstr_field(&man, "schema", "") != "cyfw.score_fixed/1" {
        fail("✗ score_fixed manifest schema is not cyfw.score_fixed/1");
    }
    let entries = match jget(&man, "files") {
        Some(Json::Obj(m)) => m,
        _ => fail("✗ score_fixed manifest missing files"),
    };
    for (rel, want) in entries {
        if !rel.starts_with("build/score_fixed/") {
            fail(format!("✗ score_fixed manifest path outside build/score_fixed: {rel}"));
        }
        let want_s = jstr(want).unwrap_or_else(|| fail(format!("✗ bad score_fixed hash for {rel}")));
        let p = root.join(rel);
        if !p.is_file() {
            fail(format!("✗ score_fixed manifest file missing: {rel}"));
        }
        match sha_file(&p) {
            Ok(got) if got == want_s => {}
            Ok(_) => fail(format!("✗ score_fixed hash mismatch: {rel}")),
            Err(e) => fail(format!("✗ score_fixed hash error {rel}: {e}")),
        }
    }
    let base = root.join("build").join("score_fixed");
    let mut actual = Vec::new();
    if base.is_dir() {
        collect_files(&base, &mut actual);
    }
    for p in actual {
        let rel = p
            .strip_prefix(root)
            .unwrap_or(&p)
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join("/");
        if !entries.contains_key(&rel) {
            fail(format!("✗ unsealed file under build/score_fixed: {rel}"));
        }
    }
    println!(
        "✓ score_fixed artifacts verified against sealed manifest ({} files)",
        entries.len()
    );
}

fn main() {
    let root = fs::canonicalize(root_of_exe()).unwrap_or_else(|_| root_of_exe());
    let selection = load_json(&root.join("corpus_selection.json"));
    let cases = jget(&selection, "cases")
        .and_then(jarr)
        .unwrap_or_else(|| fail("✗ corpus_selection.json has no cases"));
    if cases.len() != 40 {
        fail(format!("✗ expected 40 cases, got {}", cases.len()));
    }
    let mut checked = 0i64;
    for c in cases {
        let cid = jstr(jget(c, "case_id").unwrap_or(&Json::Null))
            .unwrap_or_else(|| fail("✗ case without case_id"));
        let man = load_json(&root.join("manifests").join(format!("{cid}.sha256.json")));
        let ff = jget(&man, "frozen_files")
            .and_then(|j| if let Json::Obj(m) = j { Some(m) } else { None })
            .unwrap_or_else(|| fail(format!("✗ missing frozen_files for {cid}")));
        for (rel, want) in ff {
            let want_s = jstr(want).unwrap_or_else(|| fail(format!("✗ bad frozen hash for {cid}/{rel}")));
            let p = root.join("frozen").join(cid).join(rel);
            let got = sha_file(&p).unwrap_or_else(|e| fail(format!("✗ frozen hash mismatch {cid}/{rel}: {e}")));
            if got != want_s {
                fail(format!("✗ frozen hash mismatch {cid}/{rel}"));
            }
            checked += 1;
        }
        let tree_hash = sha256(canon_dumps(&Json::Obj(ff.clone())).as_bytes());
        let want_tree = jstr_field(&man, "frozen_tree_sha256", "");
        if tree_hash != want_tree {
            fail(format!("✗ frozen tree hash mismatch {cid}"));
        }
    }
    println!("✓ verified {checked} frozen file seals across {} cases", cases.len());

    let seals = load_json(&root.join("manifests").join("bundles.sha256.json"));
    let sealed_files = jget(&seals, "files")
        .and_then(|j| if let Json::Obj(m) = j { Some(m) } else { None })
        .unwrap_or_else(|| fail("✗ bundle seal missing files"));
    for (rel, want) in sealed_files {
        let want_s = jstr(want).unwrap_or_else(|| fail(format!("✗ bundle seal bad hash: {rel}")));
        let p = root.join(rel);
        if !p.exists() || sha_file(&p).map(|x| x != want_s).unwrap_or(true) {
            fail(format!("✗ bundle seal mismatch: {rel}"));
        }
    }
    if sha256(canon_dumps(&Json::Obj(sealed_files.clone())).as_bytes())
        != jstr_field(&seals, "root_sha256", "")
    {
        fail("✗ bundle root seal mismatch");
    }
    let required = [
        "Makefile",
        "README.md",
        "tools/seal_bundles.rs",
        "tools/verify_cy_fw.rs",
        "tools/cy_fw_prove.rs",
        "tools/cy_fw_fuzz.rs",
        "tools/cy_fw_lift.rs",
        "tools/cy_fw_uncall.rs",
        "tools/score_cy_fw.rs",
        "tools/cy_fw_select.rs",
        "tools/merge_proofs.rs",
        "tools/verify_proof.c",
    ];
    for req in required {
        if !sealed_files.contains_key(req) {
            fail(format!("✗ tooling not sealed: {req}"));
        }
    }
    println!(
        "✓ verified bundle seal over {} artifacts including tools/Makefile/README",
        sealed_files.len()
    );
    verify_score_fixed_manifest(&root, sealed_files);

    // Always rebuild the C checker from the sealed source into a fresh temp
    // path so a stale or tampered build/verify_proof cannot be reused.
    let verify_src = root.join("tools").join("verify_proof.c");
    let verify_bin = env::temp_dir().join(format!("cy_fw_verify_proof_{}", std::process::id()));
    let cc_st = Command::new("cc")
        .args(["-O2", "-std=c11", "-Wall", "-Wextra"])
        .arg(&verify_src)
        .arg("-o")
        .arg(&verify_bin)
        .status();
    match cc_st {
        Ok(s) if s.success() => {}
        Ok(_) => fail("✗ verify_proof.c failed to compile"),
        Err(e) => fail(format!("✗ failed to compile verify_proof.c: {e}")),
    }
    let mut proof_files: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = fs::read_dir(root.join("proofs")) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file()
                && p.file_name()
                    .map(|n| n.to_string_lossy().ends_with(".proof.json"))
                    .unwrap_or(false)
            {
                proof_files.push(p);
            }
        }
    }
    proof_files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    for pf in &proof_files {
        let out = match Command::new(&verify_bin).arg(pf).output() {
            Ok(o) => o,
            Err(e) => fail(format!("✗ verify_proof spawn failed on {}: {e}", pf.display())),
        };
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let tail: String = err
                .chars()
                .skip(err.chars().count().saturating_sub(300))
                .collect();
            fail(format!(
                "✗ verify_proof failed on {}: {tail}",
                pf.file_name().unwrap_or_default().to_string_lossy()
            ));
        }
    }
    let _ = fs::remove_file(&verify_bin);
    let summary = load_json(&root.join("manifests").join("proof_summary.json"));
    if jstr_field(&summary, "schema", "") != "cyfw.proof_summary/4" {
        fail("✗ proof summary schema not v4");
    }
    let mut lifted_total = 0i64;
    for c in cases {
        let cid = jstr(jget(c, "case_id").unwrap_or(&Json::Null))
            .unwrap_or_else(|| fail("✗ case without case_id"));
        lifted_total += lifted_count(&root, cid);
    }
    let attempted = jint_field(&summary, "proofs_attempted", -1);
    let emitted = jint_field(&summary, "proofs_emitted", -1);
    let over = jint_field(&summary, "proofs_over_budget", -1);
    let verified_count = jint_field(&summary, "proofs_verified", -1);
    let unproven = jint_field(&summary, "proofs_unproven", -1);
    if emitted != proof_files.len() as i64
        || verified_count != emitted
        || attempted != lifted_total
        || over < 0
        || unproven != over
        || emitted + over != lifted_total
    {
        fail("✗ proof summary count mismatch");
    }
    let complete = over == 0 && emitted == lifted_total;
    if jbool_field(&summary, "all_verify_proof_pass", false) != complete {
        fail("✗ proof summary all_verify_proof_pass is not truthful");
    }
    if jbool_field(&summary, "all_lifted_proofs_verified", false) != complete {
        fail("✗ proof summary all_lifted_proofs_verified is not truthful");
    }
    let want_status = if complete { "complete" } else { "partial" };
    if jstr_field(&summary, "status", "") != want_status {
        fail(format!("✗ proof summary status must be {want_status}"));
    }
    let budget = jget(&summary, "per_proof_time_budget_seconds")
        .and_then(jnum)
        .unwrap_or(0.0);
    if !(budget >= 1.0 && budget <= 3600.0) {
        fail(format!("✗ invalid proof budget {budget} s"));
    }
    let max_wall = jget(&summary, "max_proof_wall_seconds")
        .and_then(jnum)
        .unwrap_or(budget + 1.0);
    if max_wall >= budget {
        fail(format!("✗ proof exceeded {budget} s budget (max {max_wall} s)"));
    }
    if complete {
        println!(
            "✓ verify_proof.c re-checked all {} emitted RUP proofs (max {} s)",
            proof_files.len(),
            max_wall
        );
    } else {
        println!(
            "✓ verify_proof.c re-checked {} emitted RUP proofs; PARTIAL proof coverage: {over}/{lifted_total} lifted functions exceeded the {budget} s budget and are NOT proved (status=partial, max emitted {max_wall} s)",
            proof_files.len()
        );
    }

    // Reproducer pairs: unmodified C~1 slice must fail; fixed slice must pass.
    let mut jobs: Vec<RepJob> = Vec::new();
    for c in cases {
        let cid = jstr(jget(c, "case_id").unwrap_or(&Json::Null))
            .unwrap_or_else(|| fail("✗ case without case_id"));
        let rdir = root.join("repros").join(cid);
        if !rdir.is_dir() {
            continue;
        }
        let sman = load_json(&root.join("manifests").join(format!("{cid}.slice.json")));
        let mut fn_names: Vec<String> = Vec::new();
        if let Some(Json::Arr(funcs)) = jget(&sman, "functions") {
            for f in funcs {
                if let Some(n) = jget(f, "name").and_then(jstr) {
                    fn_names.push(n.to_string());
                }
            }
        }
        fn_names.sort_by(|a, b| b.len().cmp(&a.len()));
        let mut rps: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = fs::read_dir(&rdir) {
            for e in rd.flatten() {
                let p = e.path();
                let name = e.file_name().to_string_lossy().to_string();
                if p.is_file() && name.starts_with("repro_") && name.ends_with(".c") {
                    rps.push(p);
                }
            }
        }
        rps.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
        for rp in rps {
            let rp_name = rp.file_name().unwrap_or_default().to_string_lossy().to_string();
            let rp_stem = rp
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let stem_fn = rp_stem
                .strip_prefix("repro_")
                .unwrap_or(&rp_stem)
                .to_string();
            let mut fn_name = stem_fn.clone();
            for cand in &fn_names {
                if stem_fn == *cand || stem_fn.starts_with(&format!("{cand}__")) {
                    fn_name = cand.clone();
                    break;
                }
            }
            let prefix_slice = root.join("slices").join(&cid).join(format!("{fn_name}.c"));
            let prefix_shim = root
                .join("shims")
                .join("slices")
                .join(&cid)
                .join(format!("{fn_name}_shim.h"));
            let fixed_dir = root
                .join("build")
                .join("score_fixed")
                .join(&cid)
                .join(&fn_name);
            let fixed_slice = fixed_dir.join(format!("{fn_name}.c"));
            let fixed_shim = fixed_dir.join(format!("{fn_name}_shim.h"));
            if !prefix_slice.exists()
                || !prefix_shim.exists()
                || !fixed_slice.exists()
                || !fixed_shim.exists()
            {
                fail(format!(
                    "✗ missing prefix/fixed slice artifacts for {cid}/{rp_name}"
                ));
            }
            jobs.push(RepJob {
                cid: cid.to_string(),
                rp,
                rp_stem,
                prefix_slice,
                prefix_shim,
                fixed_slice,
                fixed_shim,
                fixed_dir,
            });
        }
    }

    let outcomes: Arc<Mutex<Vec<Option<bool>>>> =
        Arc::new(Mutex::new(vec![None; jobs.len()]));
    let next = Arc::new(AtomicUsize::new(0));
    let jobs_ref = &jobs;
    let root_ref = &root;
    thread::scope(|scope| {
        for _ in 0..8 {
            let outcomes = Arc::clone(&outcomes);
            let next = Arc::clone(&next);
            scope.spawn(move || loop {
                let idx = next.fetch_add(1, Ordering::SeqCst);
                if idx >= jobs_ref.len() {
                    break;
                }
                let j = &jobs_ref[idx];
                let mut results: BTreeMap<&str, Option<bool>> = BTreeMap::new();
                for (label, sl, sh, inc) in [
                    (
                        "prefix",
                        &j.prefix_slice,
                        &j.prefix_shim,
                        j.prefix_shim.parent().unwrap().to_path_buf(),
                    ),
                    (
                        "fixed",
                        &j.fixed_slice,
                        &j.fixed_shim,
                        j.fixed_dir.clone(),
                    ),
                ] {
                    let binp = root_ref
                        .join("build")
                        .join(format!("verify_{}_{}_{}", j.cid, j.rp_stem, label));
                    let mut cmd = Command::new("clang");
                    cmd.args([
                        "-std=gnu11",
                        "-fsanitize=address,undefined",
                        "-fno-sanitize=builtin",
                        "-fno-omit-frame-pointer",
                        "-w",
                        "-Wno-error=int-conversion",
                        "-Wno-error=incompatible-function-pointer-types",
                        "-Wno-error=incompatible-pointer-types",
                        "-Wno-error=return-type",
                    ]);
                    cmd.arg(format!("-DCYFW_SLICE_FILE=\"{}\"", sl.display()));
                    cmd.arg(format!("-DCYFW_SLICE_SHIM=\"{}\"", sh.display()));
                    cmd.arg("-I").arg(&inc);
                    cmd.arg("-I")
                        .arg(root_ref.join("shims").join("generated").join(&j.cid).join("inc"));
                    cmd.arg(&j.rp);
                    cmd.arg("-o").arg(&binp);
                    let cp = run_timeout(&mut cmd, Duration::from_secs(120));
                    let Some((code, _, _)) = cp else {
                        results.insert(label, None);
                        continue;
                    };
                    if code != 0 {
                        results.insert(label, None);
                        continue;
                    }
                    let mut run = Command::new(SANDBOX);
                    run.args(["-p", NO_NET]).arg(&binp);
                    run.env("ASAN_OPTIONS", "detect_leaks=0:abort_on_error=1:symbolize=0");
                    run.env("UBSAN_OPTIONS", "halt_on_error=1:print_stacktrace=0");
                    let failed = match run_timeout(&mut run, Duration::from_secs(20)) {
                        None => true,
                        Some((rc, out, _)) => rc != 0 || out.contains("DIVERGENCE"),
                    };
                    results.insert(label, Some(failed));
                }
                let ok = results.get("prefix").copied().flatten() == Some(true)
                    && results.get("fixed").copied().flatten() == Some(false);
                outcomes.lock().unwrap()[idx] = Some(ok);
            });
        }
    });
    let outs = outcomes.lock().unwrap().clone();
    let ran = outs.len() as i64;
    let matched = outs.iter().filter(|x| **x == Some(true)).count() as i64;
    let unmatched = ran - matched;
    println!(
        "✓ offline reproducer pairs re-executed with network denied: {ran} ({matched} C~1-fails/C-passes matched, {unmatched} unmatched)"
    );

    let mut compiled = 0i64;
    let mut fuzz_pass = 0i64;
    let mut fuzz_fail_repro = 0i64;
    let mut fuzz_fail_timeout = 0i64;
    let mut inputs = 0i64;
    let mut anti_count = 0i64;
    let mut witness_count = 0i64;
    let mut bucket_count = 0i64;
    let mut discarded_count = 0i64;
    let implemented_faults: BTreeSet<String> = [
        "torn_mmio_read",
        "stuck_poll_bit",
        "alloc_fail_step",
        "dma_reorder",
        "irq_dropped",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let legacy_faults: BTreeSet<String> = [
        "torn_mmio_read",
        "stuck_poll_bit",
        "alloc_fail_step",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let mut legacy_fuzz_cases = 0i64;
    for c in cases {
        let cid = jstr(jget(c, "case_id").unwrap_or(&Json::Null))
            .unwrap_or_else(|| fail("✗ case without case_id"));
        let fz = load_json(&root.join("results").join(format!("{cid}.fuzz.json")));
        let fz_schema = jstr_field(&fz, "schema", "");
        let expected_faults: &BTreeSet<String> = match fz_schema {
            "cyfw.fuzz/5" => &implemented_faults,
            "cyfw.fuzz/4" => { legacy_fuzz_cases += 1; &legacy_faults }
            _ => fail(format!("✗ fuzz schema not v4/v5 for {cid}")),
        };
        let expected_deny = root.join("ground_truth").to_string_lossy().to_string();
        if !jbool_field(&fz, "deny_read_enforced", false)
            || jstr_field(&fz, "deny_read", "") != expected_deny
        {
            fail(format!(
                "✗ fuzz deny-read not enforced for {cid} (want exact {expected_deny})"
            ));
        }
        if set_strings(jget(&fz, "fault_model")) != *expected_faults {
            fail(format!(
                "✗ fuzz fault_model does not match implemented faults for {cid}"
            ));
        }
        let slices = jget(&fz, "slices")
            .and_then(jarr)
            .unwrap_or_else(|| fail(format!("✗ fuzz slices missing for {cid}")));
        for r in slices {
            let fname = jstr_field(r, "function", "?");
            if !jbool_field(r, "compile_ok", false) {
                continue;
            }
            if set_strings(jget(r, "fault_model")) != *expected_faults {
                fail(format!(
                    "✗ slice fault_model does not match implemented faults for {cid}/{fname}"
                ));
            }
            compiled += 1;
            inputs += jint_field(r, "inputs_executed", 0);
            let af = jstr_field(r, "anti_frame_file", "");
            if af.is_empty() || !root.join(af).exists() {
                fail(format!("✗ missing anti-frame spec for {cid}/{fname}"));
            }
            anti_count += 1;
            if jint_field(r, "lazy_init_depth", -1) != 3 {
                fail(format!("✗ lazy init depth not 3 for {cid}/{fname}"));
            }
            match jstr_field(r, "status", "") {
                "pass" => {
                    let seq = match jget(r, "sequences_executed") {
                        Some(v) if !matches!(v, Json::Null) => jint(v).unwrap_or(0),
                        _ => jint_field(r, "inputs_executed", 0),
                    };
                    if seq < 100000 {
                        fail(format!("✗ fuzz gate not passed for {cid}/{fname}"));
                    }
                    fuzz_pass += 1;
                }
                "fail_sanitizer" => {
                    let has_repro = match jget(r, "reproduced_fail_iter") {
                        Some(v) if !matches!(v, Json::Null) => true,
                        _ => false,
                    };
                    if !has_repro
                        || !root
                            .join("repros")
                            .join(cid)
                            .join(format!("repro_{fname}.c"))
                            .exists()
                    {
                        fail(format!(
                            "✗ fuzz fail without minimized repro for {cid}/{fname}"
                        ));
                    }
                    let wfs = jget(r, "witness_files").and_then(jarr).unwrap_or(&[]);
                    if wfs.is_empty() {
                        fail(format!(
                            "✗ fuzz fail without incorrectness witness for {cid}/{fname}"
                        ));
                    }
                    for wf in wfs {
                        let wf = jstr(wf).unwrap_or("");
                        if !root.join(wf).exists() {
                            fail(format!("✗ missing witness file {wf}"));
                        }
                        witness_count += 1;
                    }
                    bucket_count += jget(r, "crash_buckets")
                        .and_then(jarr)
                        .map(|a| a.len() as i64)
                        .unwrap_or(0);
                    discarded_count += jint_field(r, "discarded_precondition_traps", 0);
                    fuzz_fail_repro += 1;
                }
                "fail_timeout" => fuzz_fail_timeout += 1,
                s => fail(format!(
                    "✗ unexpected fuzz status for {cid}/{fname}: {s}"
                )),
            }
        }
    }
    let fs = load_json(&root.join("manifests").join("fuzz_summary.json"));
    if jstr_field(&fs, "schema", "") != "cyfw.fuzz_summary/4"
        || jint_field(&fs, "compilable_slices", -1) != compiled
        || jint_field(&fs, "slices_fuzz_pass", -1) != fuzz_pass
        || jint_field(&fs, "inputs_executed", -1) != inputs
        || jint_field(&fs, "anti_frame_specs", -1) != anti_count
        || jint_field(&fs, "incorrectness_witnesses", -1) != witness_count
        || jint_field(&fs, "crash_buckets", -1) != bucket_count
        || jint_field(&fs, "discarded_precondition_traps", -1) != discarded_count
    {
        fail("✗ fuzz summary mismatch");
    }
    println!(
        "✓ stateful fuzz gate: {fuzz_pass} pass / {fuzz_fail_repro} fail-reproduced / {fuzz_fail_timeout} timeout of {compiled} slices ({inputs} sequence executions); anti-frames {anti_count}, witnesses {witness_count}, crash buckets {bucket_count}"
    );
    let us = load_json(&root.join("manifests").join("uncall_summary.json"));
    if jstr_field(&us, "schema", "") != "cyfw.uncall_summary/1" {
        fail("✗ uncall summary schema not v1");
    }
    let mut lifted_total2 = 0i64;
    for c in cases {
        let cid = jstr(jget(c, "case_id").unwrap_or(&Json::Null))
            .unwrap_or_else(|| fail("✗ case without case_id"));
        lifted_total2 += lifted_count(&root, cid);
    }
    let mut uncall_files = 0i64;
    let uncall_base = root.join("uncall");
    if uncall_base.is_dir() {
        if let Ok(rd) = fs::read_dir(&uncall_base) {
            for e in rd.flatten() {
                if e.path().is_dir() {
                    if let Ok(rd2) = fs::read_dir(e.path()) {
                        for f in rd2.flatten() {
                            if f.path().is_file()
                                && f.file_name().to_string_lossy().ends_with(".json")
                            {
                                uncall_files += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    if jint_field(&us, "lifted_functions", -1) != lifted_total2
        || uncall_files != lifted_total2
    {
        fail("✗ uncall artifact count mismatch");
    }
    println!(
        "✓ reversible uncall: {}/{} forward target entry-state solves across {uncall_files} lifted functions; revcheck --tol 0 pass {}; inverse execution not verified",
        jint_field(&us, "solved_targets", 0),
        jint_field(&us, "total_targets", 0),
        jint_field(&us, "revcheck_tol0_pass", 0)
    );

    for name in ["CY_FW_SCORECARD.md", "cy_fw_aggregate.json"] {
        let p = root.join(name);
        let side = root.join(format!("{name}.sha256"));
        let line = fs::read_to_string(&side)
            .unwrap_or_else(|e| fail(format!("✗ report seal mismatch: {name}: {e}")));
        let want = line.split_whitespace().next().unwrap_or("");
        if !p.exists() || sha_file(&p).map(|x| x != want).unwrap_or(true) {
            fail(format!("✗ report seal mismatch: {name}"));
        }
    }
    let agg = load_json(&root.join("cy_fw_aggregate.json"));
    if (jget(&agg, "api_cost_usd").and_then(jnum).unwrap_or(-1.0) - 0.0).abs() > 1e-12 {
        fail("✗ API cost is not $0.00");
    }
    let a = match jget(&agg, "aggregate") {
        Some(Json::Obj(m)) => m,
        _ => fail("✗ aggregate missing aggregate block"),
    };
    let aget = |k: &str| a.get(k);
    if aget("lifted_functions").and_then(jint).unwrap_or(-1) != lifted_total2 {
        fail("✗ aggregate lifted count mismatch");
    }
    if aget("slices_compiled").and_then(jint).unwrap_or(-1) != compiled
        || aget("slices_fuzz_pass").and_then(jint).unwrap_or(-1) != fuzz_pass
    {
        fail("✗ aggregate fuzz count mismatch");
    }
    if aget("matched_upstream_fixes").and_then(jint).unwrap_or(-1) != matched
        || aget("reproducers_checked").and_then(jint).unwrap_or(-1) != ran
    {
        fail("✗ aggregate reproducer count mismatch");
    }
    if aget("fuzz_slices_fail_reproduced").and_then(jint).unwrap_or(-1) != fuzz_fail_repro
        || aget("fuzz_slices_fail_timeout").and_then(jint).unwrap_or(-1) != fuzz_fail_timeout
    {
        fail("✗ aggregate fuzz failure classification mismatch");
    }
    if aget("anti_frame_specs").and_then(jint).unwrap_or(-1) != anti_count
        || aget("incorrectness_witnesses").and_then(jint).unwrap_or(-1) != witness_count
        || aget("fuzz_crash_buckets").and_then(jint).unwrap_or(-1) != bucket_count
        || aget("uncall_solved_targets").and_then(jint).unwrap_or(-1)
            != jint_field(&us, "solved_targets", 0)
    {
        fail("✗ aggregate v4 anti-frame/witness/uncall mismatch");
    }
    if jstr_field(&agg, "schema", "") != "cyfw.aggregate/5" {
        fail("✗ aggregate schema not v5");
    }
    if !matches!(jget(&agg, "v4_metrics"), Some(Json::Obj(_)))
        || !matches!(jget(&agg, "v5_metrics"), Some(Json::Obj(_)))
        || !matches!(jget(&agg, "v3_metrics"), Some(Json::Obj(_)))
        || !matches!(jget(&agg, "baseline_v2"), Some(Json::Obj(_)))
    {
        fail("✗ aggregate missing v2/v3/v4/v5 comparison tables");
    }
    let mut selected = 0i64;
    for c in cases {
        let cid = jstr(jget(c, "case_id").unwrap_or(&Json::Null))
            .unwrap_or_else(|| fail("✗ case without case_id"));
        let s = load_json(&root.join("manifests").join(format!("{cid}.slice.json")));
        selected += jint_field(&s, "selected_functions", 0);
    }
    if aget("total_extracted").and_then(jint).unwrap_or(-1) != selected
        || aget("total_compiled").and_then(jint).unwrap_or(-1) != compiled
    {
        fail("✗ aggregate exhaustive extracted/compiled mismatch");
    }
    if aget("total_uncompilable").and_then(jint).unwrap_or(-1) != selected - compiled {
        fail("✗ aggregate uncompilable mismatch");
    }
    if aget("lift_attempted").and_then(jint).unwrap_or(-1) != compiled
        || aget("fuzzed_functions").and_then(jint).unwrap_or(-1) != compiled
    {
        fail("✗ exhaustive zero-skip gate failed: lift_attempted/fuzzed != compiled");
    }
    if aget("revcheck_attempted").and_then(jint).unwrap_or(-1) != lifted_total2
        || aget("proof_attempted").and_then(jint).unwrap_or(-1) != lifted_total2
    {
        fail("✗ revcheck/proof attempted != lifted total");
    }
    if jint_field(&fs, "compilable_slices", -1) != compiled {
        fail("✗ fuzz summary compilable_slices != compiled");
    }
    if legacy_fuzz_cases > 0 {
        eprintln!(
            "! legacy fuzz artifacts: {legacy_fuzz_cases}/40 cases were produced before dma_reorder/irq_dropped existed; rerun fuzz to exercise all 5 implemented faults"
        );
    }
    println!("✓ exhaustive v5 coverage gates, fuzz deny-read flags, v2/v3/v4/v5 scorecard, aggregate, and $0.00 API cost verified");
    if !complete {
        eprintln!(
            "✗ verify_cy_fw PARTIAL: {over}/{lifted_total} lifted functions are unproven; refusing PASS"
        );
        if let Some(Json::Arr(list)) = jget(&summary, "over_budget") {
            for it in list {
                eprintln!(
                    "  unproven: {}/{}",
                    jstr_field(it, "case_id", "?"),
                    jstr_field(it, "function", "?")
                );
            }
        }
        std::process::exit(1);
    }
    println!("✓ verify_cy_fw PASS");
}
