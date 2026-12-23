//! cy_fw_select — deterministic upstream corpus discovery and freeze.
//!
//! Standalone Rust (std only). Preserves the corpus selection contract:
//! select 5 recent non-merge fix commits per hardware subsystem, freeze the
//! unmodified parent translation unit and local headers, seal manifests, fill
//! ground_truth/, lock it at mode 000, and delete the staging clone.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::time::{SystemTime, UNIX_EPOCH};

// ---- compact SHA-256 (std-only) ---------------------------------------------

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
fn sha256(data: &[u8]) -> String {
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
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];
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

// ---- tiny JSON builder/writer ----------------------------------------------

#[derive(Clone, Debug)]
enum J {
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

fn js(s: &str) -> J {
    J::Str(s.to_string())
}
fn jn_i(n: i64) -> J {
    J::Num(n.to_string())
}
fn jn_u(n: usize) -> J {
    J::Num(n.to_string())
}
fn jn_f3(x: f64) -> J {
    let r = (x * 1000.0).round() / 1000.0;
    let mut s = format!("{}", r);
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        s.push_str(".0");
    }
    J::Num(s)
}
fn arr_str(v: &[String]) -> J {
    J::Arr(v.iter().map(|x| js(x)).collect())
}
fn arr_paths(v: &[&str]) -> J {
    J::Arr(v.iter().map(|x| js(x)).collect())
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
            c if (c as u32) > 0x7f => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

fn write_pretty(v: &J, ind: usize, out: &mut String, sort_keys: bool) {
    match v {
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
                write_pretty(x, ind + 2, out, sort_keys);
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
            let mut pairs: Vec<&(String, J)> = m.iter().collect();
            if sort_keys {
                pairs.sort_by(|a, b| a.0.cmp(&b.0));
            }
            out.push_str("{\n");
            for (i, (k, x)) in pairs.iter().enumerate() {
                out.push_str(&" ".repeat(ind + 2));
                out.push('"');
                out.push_str(&esc(k));
                out.push_str("\": ");
                write_pretty(x, ind + 2, out, sort_keys);
                if i + 1 != pairs.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&" ".repeat(ind));
            out.push('}');
        }
    }
}

/// Canonical sorted-key JSON formatting for mapping hashes.
fn compact_sorted(v: &J) -> String {
    match v {
        J::Bool(b) => if *b { "true".into() } else { "false".into() },
        J::Num(s) => s.clone(),
        J::Str(s) => format!("\"{}\"", esc(s)),
        J::Arr(a) => {
            let parts: Vec<String> = a.iter().map(compact_sorted).collect();
            format!("[{}]", parts.join(", "))
        }
        J::Obj(m) => {
            let mut pairs: Vec<&(String, J)> = m.iter().collect();
            pairs.sort_by(|a, b| a.0.cmp(&b.0));
            let parts: Vec<String> = pairs
                .iter()
                .map(|(k, x)| format!("\"{}\": {}", esc(k), compact_sorted(x)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
    }
}

// ---- regex-equivalent predicates -------------------------------------------

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn has_token(hay: &str, tok: &str) -> bool {
    let mut from = 0usize;
    while let Some(rel) = hay[from..].find(tok) {
        let start = from + rel;
        let end = start + tok.len();
        let before = hay[..start]
            .chars()
            .next_back()
            .map(|c| !is_word_char(c))
            .unwrap_or(true);
        let after = hay[end..]
            .chars()
            .next()
            .map(|c| !is_word_char(c))
            .unwrap_or(true);
        if before && after {
            return true;
        }
        from = end;
        if from > hay.len() {
            break;
        }
    }
    false
}

fn fix_subject(subject: &str) -> bool {
    let l = subject.to_ascii_lowercase();
    let tokens = [
        "fix", "fixes", "fixing", "fixed", "bug", "bugfix", "overflow", "underflow",
        "leak", "uaf", "oob", "race", "hang", "stall", "corrupt", "corruption",
        "corrupted", "wrap", "broken", "wrong", "prevent", "avoid",
    ];
    if tokens.iter().any(|t| has_token(&l, t)) {
        return true;
    }
    ["use-after-free", "double-free", "double free", "out-of-bounds", "out of bounds", "bounds check"]
        .iter()
        .any(|s| l.contains(s))
}

fn exclude_subject(subject: &str) -> bool {
    let l = subject.to_ascii_lowercase();
    for sub in ["kernel-doc", "const qualifier", "spelling", "whitespace", "checkpatch", "maintainers"] {
        if l.contains(sub) {
            return true;
        }
    }
    if ["typo", "comment", "documentation"].iter().any(|t| has_token(&l, t)) {
        return true;
    }
    // \brename\b.*\bto\b (single line)
    let mut from = 0usize;
    while let Some(rel) = l[from..].find("rename") {
        let start = from + rel;
        let end = start + 6;
        let before = l[..start]
            .chars()
            .next_back()
            .map(|c| !is_word_char(c))
            .unwrap_or(true);
        let after = l[end..]
            .chars()
            .next()
            .map(|c| !is_word_char(c))
            .unwrap_or(true);
        if before && after && has_token(&l[end..], "to") {
            return true;
        }
        from = end;
        if from >= l.len() {
            break;
        }
    }
    false
}

// ---- filesystem / git helpers ----------------------------------------------

const STAGING: &str = "/tmp/cy_fw_linux_staging";
const SINCE: &str = "2023-01-01T00:00:00Z";
const UNTIL: &str = "2026-07-01T00:00:00Z";
const PER_SUBSYSTEM: usize = 5;
const MIN_FREE_GIB: f64 = 10.0;

struct Sub {
    id: &'static str,
    label: &'static str,
    paths: &'static [&'static str],
}

const SUBSYSTEMS: &[Sub] = &[
    Sub { id: "virtio", label: "virtio", paths: &["drivers/virtio/"] },
    Sub { id: "nvme", label: "nvme", paths: &["drivers/nvme/host/"] },
    Sub { id: "net_ethernet", label: "net/ethernet", paths: &["drivers/net/ethernet/"] },
    Sub { id: "usb_host", label: "usb/host", paths: &["drivers/usb/host/"] },
    Sub { id: "spi_i2c", label: "spi + i2c/busses", paths: &["drivers/spi/", "drivers/i2c/busses/"] },
    Sub { id: "mmc_host", label: "mmc/host", paths: &["drivers/mmc/host/"] },
    Sub { id: "dma", label: "dma", paths: &["drivers/dma/"] },
    Sub { id: "firmware", label: "firmware", paths: &["drivers/firmware/"] },
];

fn fail(msg: &str) -> ! {
    eprintln!("{}", msg);
    process::exit(1);
}

fn free_gib() -> f64 {
    let out = Command::new("df").args(["-Pk", "/"]).output();
    let Ok(o) = out else { return 0.0 };
    let text = String::from_utf8_lossy(&o.stdout);
    let line = text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("");
    let cols: Vec<&str> = line.split_whitespace().collect();
    if cols.len() >= 4 {
        cols[3].parse::<f64>().unwrap_or(0.0) / (1024.0 * 1024.0)
    } else {
        0.0
    }
}

fn git(args: &[String], binary: bool, check: bool) -> Vec<u8> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(STAGING);
    for a in args {
        cmd.arg(a);
    }
    let out = cmd.output().unwrap_or_else(|e| fail(&format!("git spawn failed: {e}")));
    if check && !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        fail(&format!(
            "git {} failed: {}",
            args.join(" "),
            err.chars().take(500).collect::<String>()
        ));
    }
    if binary {
        out.stdout
    } else {
        out.stdout
    }
}

fn git_string(args: &[String]) -> String {
    String::from_utf8_lossy(&git(args, false, true)).to_string()
}

fn set_mode(p: &Path, mode: u32) {
    if let Ok(md) = fs::symlink_metadata(p) {
        let mut perm = md.permissions();
        perm.set_mode(mode);
        let _ = fs::set_permissions(p, perm);
    }
}

fn chmod_tree(p: &Path) {
    let Ok(md) = fs::symlink_metadata(p) else { return };
    if md.is_dir() {
        set_mode(p, 0o700);
        if let Ok(rd) = fs::read_dir(p) {
            let entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            for e in entries {
                chmod_tree(&e);
            }
        }
    } else {
        set_mode(p, 0o600);
    }
}

fn unlink_dir(p: &Path) {
    if !p.exists() {
        return;
    }
    chmod_tree(p);
    let _ = fs::remove_dir_all(p);
}

fn walk_files(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(md) = fs::symlink_metadata(&p) else { continue };
        if md.is_dir() {
            walk_files(&p, base, out);
        } else if md.is_file() {
            let rel = p
                .strip_prefix(base)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, p));
        }
    }
}

fn sha256_tree(d: &Path) -> BTreeMap<String, String> {
    let mut files = Vec::new();
    walk_files(d, d, &mut files);
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = BTreeMap::new();
    for (rel, p) in files {
        if let Ok(b) = fs::read(&p) {
            out.insert(rel, sha256(&b));
        }
    }
    out
}

fn base_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

fn root_dir() -> PathBuf {
    if let Some(a) = env::args().nth(1) {
        return PathBuf::from(a);
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(p) = exe.parent().and_then(|p| p.parent()) {
            if p.join("manifests").is_dir() || p.join("corpus_selection.json").is_file() {
                return p.to_path_buf();
            }
        }
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

// ---- main -------------------------------------------------------------------

struct Picked {
    sha: String,
    date: String,
    subject: String,
    parent: String,
    target: String,
}

struct Case {
    sha: String,
    date: String,
    subject: String,
    parent: String,
    target: String,
    case_id: String,
    subsystem: String,
    index: usize,
}

fn main() {
    let root = root_dir();
    let staging = PathBuf::from(STAGING);
    if !staging.exists() {
        fail(&format!("staging clone missing: {}", STAGING));
    }
    let free_before = free_gib();
    if free_before < MIN_FREE_GIB {
        fail(&format!("disk guard failed before extraction: {:.2} GiB free", free_before));
    }
    for d in ["frozen", "ground_truth", "manifests"] {
        let p = root.join(d);
        if p.exists() {
            unlink_dir(&p);
        }
        fs::create_dir_all(&p).unwrap_or_else(|e| fail(&format!("{}: {e}", p.display())));
    }

    let mut subsystems_log: Vec<J> = Vec::new();
    let mut cases: Vec<Case> = Vec::new();
    for sub in SUBSYSTEMS {
        let mut args: Vec<String> = vec![
            "log".into(),
            "--no-merges".into(),
            format!("--since={}", SINCE),
            format!("--until={}", UNTIL),
            "--format=%H%x09%cI%x09%s".into(),
            "--".into(),
        ];
        for p in sub.paths {
            args.push((*p).to_string());
        }
        let logout = git_string(&args);
        let mut rows: Vec<(String, String, String)> = Vec::new();
        for line in logout.lines() {
            let mut it = line.splitn(3, '\t');
            let Some(sha) = it.next() else { continue };
            let Some(date) = it.next() else { continue };
            let Some(subject) = it.next() else { continue };
            if !fix_subject(subject) || exclude_subject(subject) {
                continue;
            }
            rows.push((sha.to_string(), date.to_string(), subject.to_string()));
        }
        rows.sort_by(|a, b| (a.1.as_str(), a.0.as_str()).cmp(&(b.1.as_str(), b.0.as_str())));
        rows.reverse();
        let mut picked: Vec<Picked> = Vec::new();
        let mut examined = 0usize;
        for (sha, date, subject) in &rows {
            examined += 1;
            let mut dargs: Vec<String> = vec![
                "diff-tree".into(),
                "--no-commit-id".into(),
                "--name-only".into(),
                "-r".into(),
                "--diff-filter=M".into(),
                sha.clone(),
                "--".into(),
            ];
            for p in sub.paths {
                dargs.push((*p).to_string());
            }
            let diff = git_string(&dargs);
            let files: Vec<String> = diff
                .lines()
                .map(|x| x.trim_end_matches('\r').to_string())
                .filter(|x| !x.is_empty())
                .collect();
            let mut c_files: Vec<String> = files
                .iter()
                .filter(|f| f.ends_with(".c"))
                .cloned()
                .collect();
            if c_files.is_empty() {
                continue;
            }
            c_files.sort();
            let target = c_files[0].clone();
            let pargs = vec!["rev-parse".into(), format!("{}^1", sha)];
            let parent = git_string(&pargs).trim().to_string();
            picked.push(Picked {
                sha: sha.clone(),
                date: date.clone(),
                subject: subject.clone(),
                parent,
                target,
            });
            if picked.len() == PER_SUBSYSTEM {
                break;
            }
        }
        if picked.len() != PER_SUBSYSTEM {
            fail(&format!("subsystem {} produced only {} cases", sub.id, picked.len()));
        }
        let mut selected_ids: Vec<String> = Vec::new();
        for (k, c) in picked.into_iter().enumerate() {
            let idx = k + 1;
            let case_id = format!("{}_{:02}_{}", sub.id, idx, &c.sha[..c.sha.len().min(10)]);
            selected_ids.push(case_id.clone());
            cases.push(Case {
                sha: c.sha,
                date: c.date,
                subject: c.subject,
                parent: c.parent,
                target: c.target,
                case_id,
                subsystem: sub.id.to_string(),
                index: idx,
            });
        }
        subsystems_log.push(J::Obj(vec![
            ("id".into(), js(sub.id)),
            ("label".into(), js(sub.label)),
            ("paths".into(), arr_paths(sub.paths)),
            ("candidates_after_subject_filter".into(), jn_u(rows.len())),
            ("examined".into(), jn_u(examined)),
            ("selected".into(), arr_str(&selected_ids)),
        ]));
    }

    // Freeze and seal all 40 cases.
    for c in &cases {
        let fdir = root.join("frozen").join(&c.case_id);
        let gdir = root.join("ground_truth").join(&c.case_id);
        fs::create_dir_all(&fdir).unwrap_or_else(|e| fail(&format!("{}: {e}", fdir.display())));
        fs::create_dir_all(gdir.join("post_fix"))
            .unwrap_or_else(|e| fail(&format!("{}: {e}", gdir.display())));

        let mut sargs = vec!["show".into(), format!("{}:{}", c.parent, c.target)];
        let blob = git(&sargs, true, true);
        let fname = base_name(&c.target);
        fs::write(fdir.join(&fname), &blob)
            .unwrap_or_else(|e| fail(&format!("freeze write failed: {e}")));

        let tdir = Path::new(&c.target)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut headers_paths: Vec<String> = Vec::new();
        sargs = vec![
            "ls-tree".into(),
            "--name-only".into(),
            c.parent.clone(),
            format!("{}/", tdir),
        ];
        let tree = git_string(&sargs);
        for p in tree.lines() {
            if p.trim_end().ends_with(".h") {
                headers_paths.push(p.trim_end().to_string());
            }
        }
        let p1 = Path::new(&tdir).parent();
        let ancestors: Vec<String> = vec![
            p1.map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
            p1.and_then(|p| p.parent())
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
        ];
        for ancestor in ancestors {
            if ancestor.is_empty() || ancestor == "." || !ancestor.starts_with("drivers/") {
                continue;
            }
            let aargs = vec![
                "ls-tree".into(),
                "--name-only".into(),
                c.parent.clone(),
                format!("{}/", ancestor),
            ];
            let atree = git_string(&aargs);
            for p in atree.lines() {
                let p = p.trim_end();
                if !p.ends_with(".h") {
                    continue;
                }
                let tail = if p.len() > ancestor.len() + 1 {
                    &p[ancestor.len() + 1..]
                } else {
                    ""
                };
                if !tail.contains('/') {
                    headers_paths.push(p.to_string());
                }
            }
        }
        let uniq: BTreeSet<String> = headers_paths.into_iter().collect();
        let mut headers_json: Vec<J> = Vec::new();
        for h in uniq {
            let hb = git(
                &vec!["show".into(), format!("{}:{}", c.parent, h)],
                true,
                true,
            );
            let dest = fdir.join(base_name(&h));
            fs::write(&dest, &hb).unwrap_or_else(|e| fail(&format!("header write failed: {e}")));
            headers_json.push(J::Obj(vec![
                ("upstream_path".into(), js(&h)),
                ("frozen_file".into(), js(&base_name(&h))),
                ("sha256".into(), js(&sha256(&hb))),
                ("bytes".into(), jn_u(hb.len())),
            ]));
        }
        let fhash = sha256_tree(&fdir);
        let mut frozen_map: Vec<(String, J)> = Vec::new();
        for (k, v) in &fhash {
            frozen_map.push((k.clone(), js(v)));
        }
        let frozen_tree_sha = sha256(compact_sorted(&J::Obj(frozen_map.clone())).as_bytes());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let manifest = J::Obj(vec![
            ("schema".into(), js("cyfw.freeze/1")),
            ("case_id".into(), js(&c.case_id)),
            ("subsystem".into(), js(&c.subsystem)),
            ("commit".into(), js(&c.sha)),
            ("parent".into(), js(&c.parent)),
            ("commit_date".into(), js(&c.date)),
            ("commit_subject".into(), js(&c.subject)),
            ("target_upstream_path".into(), js(&c.target)),
            ("frozen_files".into(), J::Obj(frozen_map)),
            ("local_headers".into(), J::Arr(headers_json)),
            ("frozen_tree_sha256".into(), js(&frozen_tree_sha)),
            ("sealed_at_unix".into(), jn_i(now as i64)),
        ]);
        let mut ms = String::new();
        write_pretty(&manifest, 0, &mut ms, true);
        ms.push('\n');
        let mpath = root.join("manifests").join(format!("{}.sha256.json", c.case_id));
        fs::write(&mpath, ms).unwrap_or_else(|e| fail(&format!("manifest write failed: {e}")));

        let msg = git_string(&vec![
            "show".into(),
            "-s".into(),
            "--format=%B".into(),
            c.sha.clone(),
        ]);
        fs::write(gdir.join("commit_message.txt"), msg).unwrap_or_else(|_| {});
        let commit = git_string(&vec![
            "show".into(),
            "-s".into(),
            "--format=%H%n%P%n%cI%n%s".into(),
            c.sha.clone(),
        ]);
        fs::write(gdir.join("commit.txt"), commit).unwrap_or_else(|_| {});
        let patch = git_string(&vec![
            "show".into(),
            "--format=".into(),
            c.sha.clone(),
            "--".into(),
            c.target.clone(),
        ]);
        fs::write(gdir.join("patch.diff"), patch).unwrap_or_else(|_| {});
        let post = git(&vec!["show".into(), format!("{}:{}", c.sha, c.target)], true, true);
        fs::write(gdir.join("post_fix").join(base_name(&c.target)), &post).unwrap_or_else(|_| {});
        fs::write(gdir.join("post_fix.sha256"), format!("{}\n", sha256(&post))).unwrap_or_else(|_| {});
    }

    // Lock ground_truth completely before any lift/proof/fuzz process.
    let gt = root.join("ground_truth");
    let mut lock_files: Vec<(PathBuf, bool)> = Vec::new();
    fn collect_lock(dir: &Path, out: &mut Vec<(PathBuf, bool)>) {
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if let Ok(md) = fs::symlink_metadata(&p) {
                    if md.is_dir() {
                        collect_lock(&p, out);
                        out.push((p, true));
                    } else {
                        out.push((p, false));
                    }
                }
            }
        }
    }
    collect_lock(&gt, &mut lock_files);
    for (p, _is_dir) in &lock_files {
        set_mode(p, 0);
    }
    set_mode(&gt, 0);
    let mode = fs::metadata(&gt)
        .map(|m| m.permissions().mode() & 0o777)
        .unwrap_or(1);
    if mode != 0 {
        fail(&format!("ground_truth lock failed: mode {:o}", mode));
    }

    unlink_dir(&staging);
    let free_after = free_gib();
    if free_after < MIN_FREE_GIB {
        fail(&format!(
            "disk guard failed after cleanup: {:.2} GiB free",
            free_after
        ));
    }

    let mut cases_json: Vec<J> = Vec::new();
    for c in &cases {
        cases_json.push(J::Obj(vec![
            ("case_id".into(), js(&c.case_id)),
            ("subsystem".into(), js(&c.subsystem)),
            ("index".into(), jn_u(c.index)),
            ("sha".into(), js(&c.sha)),
            ("parent".into(), js(&c.parent)),
            ("date".into(), js(&c.date)),
            ("subject".into(), js(&c.subject)),
            ("target".into(), js(&c.target)),
        ]));
    }
    let selection_log = J::Obj(vec![
        ("schema".into(), js("cyfw.corpus_selection/1")),
        ("staging_clone".into(), js(STAGING)),
        (
            "clone_filter".into(),
            js("blob:none + --no-checkout + --shallow-since=2020-01-01"),
        ),
        (
            "window".into(),
            J::Obj(vec![("since".into(), js(SINCE)), ("until".into(), js(UNTIL))]),
        ),
        ("per_subsystem".into(), jn_u(PER_SUBSYSTEM)),
        ("fix_subject_regex".into(), js(r"(?i)(?:\bfix(?:es|ing|ed)?\b|\bbug(?:fix)?\b|\boverflow\b|\bunderflow\b|\bleak\b|use-after-free|\buaf\b|double[- ]free|out[- ]of[- ]bounds|\boob\b|\brace\b|\bhang\b|\bstall\b|\bcorrupt(?:ion|ed)?\b|\bwrap\b|\bbroken\b|\bwrong\b|bounds check|\bprevent\b|\bavoid\b)")),
        ("fix_subject_exclude_regex".into(), js(r"(?i)(?:kernel-doc|\btypo\b|\bcomment\b|\bdocumentation\b|const qualifier|\brename\b.*\bto\b|spelling|whitespace|checkpatch|maintainers)")),
        ("non_merge".into(), J::Bool(true)),
        ("subsystems".into(), J::Arr(subsystems_log)),
        ("disk_free_gib_before".into(), jn_f3(free_before)),
        ("cases".into(), J::Arr(cases_json)),
        ("case_count".into(), jn_u(cases.len())),
        ("ground_truth_mode".into(), js(&format!("0o{:o}", mode))),
        ("staging_deleted".into(), J::Bool(!staging.exists())),
        ("disk_free_gib_after".into(), jn_f3(free_after)),
        ("disk_guard_min_gib".into(), jn_u(MIN_FREE_GIB as usize)),
    ]);
    let mut ss = String::new();
    write_pretty(&selection_log, 0, &mut ss, false);
    ss.push('\n');
    let spath = root.join("corpus_selection.json");
    fs::write(&spath, ss).unwrap_or_else(|e| fail(&format!("{}: {e}", spath.display())));
    println!(
        "selected and froze {} commit pairs; ground_truth mode 0o{:o}; staging deleted={}; free={:.2} GiB",
        cases.len(),
        mode,
        !staging.exists(),
        free_after
    );
}
