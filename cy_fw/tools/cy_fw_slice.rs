//! cy_fw_slice — AST-assisted verbatim function slicer for frozen upstream C.
//!
//! Never reads ground_truth/ and never modifies frozen/. For each case it:
//!   1. runs clang -Xclang -ast-dump=json on the frozen TU with the generated
//!      synth.h (unrelated diagnostics are counted, not fatal);
//!   2. parses exact top-level function spans from frozen source;
//!   3. ranks driver functions touching ring/queue/index math, MMIO, DMA,
//!      IRQ, length/offset arithmetic and goto error cleanup (top 12/case);
//!   4. emits slices/<case>/<F>.c with the verbatim function span plus
//!      shims/slices/<case>/<F>_shim.h synthesized with up to 8 clang passes;
//!   5. compiles each slice with ASan/UBSan to verify it is buildable;
//!   6. writes manifests/<case>.slice.json with SHA-256 and exact diagnostics.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

// ---- compact SHA-256 (std-only) ----
const K: [u32; 64] = [
    0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
    0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
    0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
    0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
    0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
    0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
    0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
    0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
];
fn sha256(data: &[u8]) -> String {
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4*i], chunk[4*i+1], chunk[4*i+2], chunk[4*i+3]]);
        }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let mut a = h[0]; let mut b = h[1]; let mut c = h[2]; let mut d = h[3];
        let mut e = h[4]; let mut f = h[5]; let mut g = h[6]; let mut hh = h[7];
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1);
            d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        h[0]=h[0].wrapping_add(a); h[1]=h[1].wrapping_add(b); h[2]=h[2].wrapping_add(c); h[3]=h[3].wrapping_add(d);
        h[4]=h[4].wrapping_add(e); h[5]=h[5].wrapping_add(f); h[6]=h[6].wrapping_add(g); h[7]=h[7].wrapping_add(hh);
    }
    h.iter().map(|x| format!("{:08x}", x)).collect()
}

fn json_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => {}
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push(' '),
            c => o.push(c),
        }
    }
    o
}

fn list_cases(root: &Path) -> Vec<String> {
    let mut v = Vec::new();
    if let Ok(rd) = fs::read_dir(root.join("manifests")) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if let Some(cid) = n.strip_suffix(".sha256.json") {
                if root.join("frozen").join(cid).is_dir() { v.push(cid.to_string()); }
            }
        }
    }
    v.sort();
    v
}

fn find_target(root: &Path, case: &str) -> Option<PathBuf> {
    let dir = root.join("frozen").join(case);
    let mut cs: Vec<PathBuf> = fs::read_dir(&dir).ok()?.flatten().map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("c")).collect();
    cs.sort();
    cs.into_iter().next()
}

fn mask_c(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0usize;
    while i < b.len() {
        if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'/' {
            while i < b.len() && b[i] != b'\n' { out[i] = b' '; i += 1; }
        } else if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'*' {
            out[i] = b' '; out[i + 1] = b' '; i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                if b[i] != b'\n' { out[i] = b' '; }
                i += 1;
            }
            if i + 1 < b.len() { out[i] = b' '; out[i + 1] = b' '; i += 2; }
        } else if b[i] == b'"' || b[i] == b'\'' {
            let q = b[i]; out[i] = b' '; i += 1;
            while i < b.len() && b[i] != q {
                if b[i] == b'\\' && i + 1 < b.len() { out[i] = b' '; out[i + 1] = b' '; i += 2; continue; }
                if b[i] != b'\n' { out[i] = b' '; }
                i += 1;
            }
            if i < b.len() { out[i] = b' '; i += 1; }
        } else { i += 1; }
    }
    out
}

#[derive(Clone)]
struct RawFunc {
    name: String,
    start_byte: usize,
    end_byte: usize,
    start_line: usize,
    end_line: usize,
    signature: String,
    text: String,
    body: String,
    score: i32,
    categories: Vec<String>,
}

fn count_lines(s: &str, upto: usize) -> usize {
    s.as_bytes()[..upto.min(s.len())].iter().filter(|&&b| b == b'\n').count() + 1
}

fn raw_functions(src: &str) -> Vec<RawFunc> {
    let masked = mask_c(src);
    let n = masked.len();
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut seg_start = 0usize;
    let mut i = 0usize;
    let bad = ["if","for","while","switch","do","struct","union","enum","typedef","return","sizeof","va_arg","typeof","__attribute__"];
    while i < n {
        let c = masked[i];
        if c == b'{' && depth == 0 {
            // header candidate in masked[seg_start..i]
            let mut hs = seg_start;
            // skip whitespace, comments, preprocessor directives at start
            loop {
                while hs < i && (masked[hs] as char).is_ascii_whitespace() { hs += 1; }
                if hs < i && masked[hs] == b'#' {
                    loop {
                        let mut cont = false;
                        while hs < i && masked[hs] != b'\n' {
                            if masked[hs] == b'\\' { cont = true; }
                            hs += 1;
                        }
                        if hs < i { hs += 1; }
                        if !cont { break; }
                        while hs < i && masked[hs] != b'\n' { hs += 1; }
                        if hs < i { hs += 1; }
                        while hs < i && (masked[hs] as char).is_ascii_whitespace() && masked[hs] != b'\n' { hs += 1; }
                    }
                    continue;
                }
                break;
            }
            let head = &masked[hs..i];
            if let Some(open_rel) = head.iter().position(|&x| x == b'(') {
                let mut pd = 0i32;
                let mut close_rel = None;
                for (k, &x) in head.iter().enumerate().skip(open_rel) {
                    if x == b'(' { pd += 1; }
                    if x == b')' { pd -= 1; if pd == 0 { close_rel = Some(k); break; } }
                }
                if let Some(cr) = close_rel {
                    let before = std::str::from_utf8(&head[..open_rel]).unwrap_or("");
                    let name_tok = before.split_whitespace().last().unwrap_or("");
                    let name: String = name_tok.chars().filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_').collect();
                    let is_func = !name.is_empty() && !bad.contains(&name.as_str())
                        && name.chars().next().map(|x| x.is_ascii_alphabetic() || x == '_').unwrap_or(false)
                        && before.contains(|ch: char| ch.is_alphabetic())
                        && !before.contains('=');
                    if is_func {
                        let mut bd = 0i32;
                        let mut k = i;
                        let mut end = 0usize;
                        while k < n {
                            if masked[k] == b'{' { bd += 1; }
                            if masked[k] == b'}' { bd -= 1; if bd == 0 { end = k + 1; break; } }
                            k += 1;
                        }
                        if end > i {
                            let start_byte = hs;
                            let text = src[start_byte..end].to_string();
                            let sig_end = hs + cr + 1;
                            let signature = src[hs..sig_end].trim().to_string();
                            let body_start = hs + open_rel;
                            let body = src[body_start..end].to_string();
                            let start_line = count_lines(src, start_byte);
                            let end_line = count_lines(src, end);
                            let (score, categories) = rank_function(&text, &name);
                            out.push(RawFunc { name, start_byte, end_byte: end, start_line, end_line, signature, text, body, score, categories });
                            seg_start = end; i = end; continue;
                        }
                    }
                }
            }
            depth += 1;
            i += 1;
        } else if c == b'{' { depth += 1; i += 1; }
        else if c == b'}' { depth -= 1; if depth < 0 { depth = 0; } i += 1; }
        else if c == b';' && depth == 0 { seg_start = i + 1; i += 1; }
        else { i += 1; }
    }
    out
}

fn count_occ(s: &str, pat: &str) -> i32 { s.matches(pat).count() as i32 }

fn rank_function(text: &str, _name: &str) -> (i32, Vec<String>) {
    let mut score = 0i32;
    let mut cats: Vec<String> = Vec::new();
    let mut add = |cat: &str, s: i32, score: &mut i32, cats: &mut Vec<String>| {
        if s > 0 { *score += s; if !cats.iter().any(|x| x == cat) { cats.push(cat.to_string()); } }
    };
    let lines = text.lines().count().max(1) as i32;
    let mmio = count_occ(text, "readl(") + count_occ(text, "writel(") + count_occ(text, "readb(")
        + count_occ(text, "writeb(") + count_occ(text, "readw(") + count_occ(text, "writew(")
        + count_occ(text, "readq(") + count_occ(text, "writeq(") + count_occ(text, "ioread") + count_occ(text, "iowrite")
        + count_occ(text, "readl_relaxed") + count_occ(text, "writel_relaxed");
    // MMIO read/write density, not just raw count.
    add("mmio", mmio * 4 + (mmio * 64 / lines), &mut score, &mut cats);
    let dma_map = count_occ(text, "dma_map") + count_occ(text, "dma_alloc") + count_occ(text, "dma_sync")
        + count_occ(text, "dma_pool_alloc") + count_occ(text, "dmaengine_desc");
    let dma_unmap = count_occ(text, "dma_unmap") + count_occ(text, "dma_free") + count_occ(text, "dma_pool_free");
    let dma = dma_map + dma_unmap;
    add("dma", dma * 4 + dma_map.min(dma_unmap) * 4, &mut score, &mut cats);
    let ring = count_occ(text, "head") + count_occ(text, "tail") + count_occ(text, "desc")
        + count_occ(text, "ring") + count_occ(text, "idx") + count_occ(text, "index")
        + count_occ(text, "phase") + count_occ(text, "cycle") + count_occ(text, "queue")
        + count_occ(text, "sq_") + count_occ(text, "cq_") + count_occ(text, "trb")
        + count_occ(text, "% ") + count_occ(text, "& ") + count_occ(text, " >> ") + count_occ(text, " << ");
    add("ring_index", ring * 2, &mut score, &mut cats);
    let barrier = count_occ(text, "dma_wmb") + count_occ(text, "dma_rmb") + count_occ(text, "dma_mb")
        + count_occ(text, "smp_wmb") + count_occ(text, "smp_rmb") + count_occ(text, "smp_mb")
        + count_occ(text, "smp_store_release") + count_occ(text, "smp_load_acquire")
        + count_occ(text, "wmb(") + count_occ(text, "rmb(") + count_occ(text, "mb(")
        + count_occ(text, "barrier(") + count_occ(text, "virt_wmb") + count_occ(text, "virt_rmb");
    add("barrier", barrier * 4, &mut score, &mut cats);
    let irq = count_occ(text, "irq") + count_occ(text, "interrupt") + count_occ(text, "handler")
        + count_occ(text, "status") + count_occ(text, "mask");
    add("irq", irq * 2, &mut score, &mut cats);
    let irq_mask_write = count_occ(text, "writel(") + count_occ(text, "iowrite32(");
    if irq > 0 && irq_mask_write > 0 { add("irq_mask_write", irq_mask_write * 3, &mut score, &mut cats); }
    let len = count_occ(text, "len") + count_occ(text, "size") + count_occ(text, "offset")
        + count_occ(text, "bytes") + count_occ(text, "count") + count_occ(text, "qsize") + count_occ(text, "depth");
    add("length", len, &mut score, &mut cats);
    let bounds = count_occ(text, "if (") + count_occ(text, ">= ") + count_occ(text, "> ") + count_occ(text, "< ") + count_occ(text, "EINVAL") + count_occ(text, "EOVERFLOW") + count_occ(text, "WARN_ON") + count_occ(text, "BUG_ON");
    add("bounds", bounds, &mut score, &mut cats);
    let err = count_occ(text, "goto ") + count_occ(text, "err_") + count_occ(text, "EINVAL")
        + count_occ(text, "ENOMEM") + count_occ(text, "ret =") + count_occ(text, "return -");
    add("error_path", err * 2, &mut score, &mut cats);
    // Goto unwind labels: a label at the start of a line followed by ':'.
    let mut labels = 0i32;
    for l in text.lines() {
        let t = l.trim_start();
        if let Some(c) = t.find(':') {
            let id = &t[..c];
            if !id.is_empty() && id.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') { labels += 1; }
        }
    }
    add("goto_unwind", labels * 3, &mut score, &mut cats);
    let alloc = count_occ(text, "kmalloc") + count_occ(text, "kzalloc") + count_occ(text, "kfree")
        + count_occ(text, "alloc") + count_occ(text, "free");
    add("alloc", alloc, &mut score, &mut cats);
    let deref = count_occ(text, "->");
    score += deref / 2;
    // Prefer compact functions slightly, but keep density dominant.
    score -= lines / 80;
    (score, cats)
}

fn diag_fields(err: &str, fallback_file: &str) -> (String, usize, String, String) {
    let line = err.lines().find(|l| l.contains("error:")).unwrap_or(err);
    let mut file = fallback_file.to_string();
    let mut lineno = 0usize;
    let mut token = String::new();
    let mut msg = line.to_string();
    if let Some(ep) = line.find(": error:") {
        let prefix = &line[..ep];
        let parts: Vec<&str> = prefix.rsplitn(3, ':').collect();
        if parts.len() >= 3 {
            lineno = parts[1].parse::<usize>().unwrap_or(0);
            file = parts[2].to_string();
        }
        msg = line[ep + 8..].to_string();
    }
    for q in ['\'', '`'] {
        if let Some(a) = msg.find(q) {
            if let Some(b) = msg[a + 1..].find(q) {
                token = msg[a + 1..a + 1 + b].to_string();
                break;
            }
        }
    }
    if token.is_empty() {
        for w in msg.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if w.len() >= 2 && !["error", "unknown", "type", "name", "expected", "use", "of", "in", "incomplete"].contains(&w) {
                token = w.to_string(); break;
            }
        }
    }
    let low = msg.to_lowercase();
    let node = if low.contains("no member") { "MemberExpr" }
        else if low.contains("unknown type") || low.contains("incomplete") { "TypeLoc/RecordDecl" }
        else if low.contains("undeclared") { "DeclRefExpr" }
        else if low.contains("called object") || low.contains("call to undeclared") { "CallExpr" }
        else if low.contains("subscripted") { "ArraySubscriptExpr" }
        else if low.contains("expected") { "FunctionDecl/Stmt" }
        else { "FunctionDecl" };
    (file, lineno, token, node.to_string())
}

fn parse_errors(stderr: &str) -> Vec<String> {
    stderr.lines().filter(|l| l.contains("error:")).map(|l| l.to_string()).collect()
}

#[derive(Default, Clone)]
struct MemberUsage { call: bool, ptr: bool, val: bool, arr_ptr: bool, arr_val: bool, arr_scalar: bool }

fn analyze_member_usage(body: &str) -> BTreeMap<String, MemberUsage> {
    let masked = mask_c(body);
    let b = masked.as_slice();
    let mut map: BTreeMap<String, MemberUsage> = BTreeMap::new();
    let mut i = 0usize;
    while i < b.len() {
        if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            let st = i; i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') { i += 1; }
            let name = String::from_utf8_lossy(&b[st..i]).to_string();
            let mut p = st;
            while p > 0 && b[p - 1].is_ascii_whitespace() { p -= 1; }
            let is_member = (p > 0 && b[p - 1] == b'.')
                || (p >= 2 && b[p - 1] == b'>' && b[p - 2] == b'-');
            if !is_member { continue; }
            let u = map.entry(name).or_default();
            let mut q = i;
            while q < b.len() && b[q].is_ascii_whitespace() { q += 1; }
            if q < b.len() && b[q] == b'(' { u.call = true; continue; }
            if q < b.len() && b[q] == b'[' {
                let mut d = 0i32; let mut r = q; let mut end = q;
                while r < b.len() {
                    if b[r] == b'[' { d += 1; }
                    else if b[r] == b']' { d -= 1; if d == 0 { end = r + 1; break; } }
                    r += 1;
                }
                let mut s2 = end;
                while s2 < b.len() && b[s2].is_ascii_whitespace() { s2 += 1; }
                if s2 + 1 < b.len() && b[s2] == b'-' && b[s2 + 1] == b'>' { u.arr_ptr = true; }
                else if s2 < b.len() && b[s2] == b'.' { u.arr_val = true; }
                else if s2 < b.len() && b[s2] == b'[' { u.arr_ptr = true; }
                else { u.arr_scalar = true; }
                continue;
            }
            if q + 1 < b.len() && b[q] == b'-' && b[q + 1] == b'>' { u.ptr = true; continue; }
            if q < b.len() && b[q] == b'.' { u.val = true; continue; }
        } else { i += 1; }
    }
    map
}

fn val_type_for(owner: &str) -> &'static str {
    match owner {
        "cyfw_v3" => "struct cyfw_v2",
        "cyfw_v2" => "struct cyfw_v1",
        "cyfw_v1" | "cyfw_v0" => "unsigned long",
        _ => "struct cyfw_v3",
    }
}

fn raw_member_type(u: &MemberUsage) -> String {
    if u.call { return "FNPTR".into(); }
    if u.arr_ptr { return "ARRPTR".into(); }
    if u.arr_val { return "ARRVAL".into(); }
    if u.arr_scalar { return "ARRSCALAR".into(); }
    if u.ptr { return "struct cyfw_any *".into(); }
    if u.val { return "VAL".into(); }
    "unsigned long".into()
}

fn format_member_decl(raw_ty: &str, member: &str, owner: &str) -> String {
    match raw_ty {
        "FNPTR" => format!("unsigned long (*{} )();", member),
        "ARRPTR" => format!("struct cyfw_any *{}[64];", member),
        "ARRVAL" => format!("{} {}[64];", val_type_for(owner), member),
        "ARRSCALAR" => format!("unsigned long {}[64];", member),
        "VAL" => format!("{} {};", val_type_for(owner), member),
        t => format!("{} {};", t, member),
    }
}

fn add_struct_member(shim: &mut String, sname: &str, member: &str, ty: &str) -> bool {
    let decl = format_member_decl(ty, member, sname);
    let needle = format!("struct {} {{", sname);
    if let Some(start) = shim.find(&needle) {
        // find closing brace of this struct
        let bytes = shim.as_bytes();
        let mut depth = 0i32; let mut end = None;
        let mut i = start + needle.len() - 1;
        while i < bytes.len() {
            if bytes[i] == b'{' { depth += 1; }
            if bytes[i] == b'}' { depth -= 1; if depth == 0 { end = Some(i); break; } }
            i += 1;
        }
        if let Some(e) = end {
            let inside = &shim[start..e];
            if inside.contains(&format!(" {};", member)) || inside.contains(&format!(" {}[", member)) || inside.contains(&format!("(*{} )", member)) { return false; }
            let mut ns = String::new();
            ns.push_str(&shim[..e]);
            if !ns.ends_with('\n') { ns.push('\n'); }
            ns.push_str("    "); ns.push_str(&decl); ns.push('\n');
            ns.push_str(&shim[e..]);
            *shim = ns;
            return true;
        }
    }
    // Try union
    let needle_u = format!("union {} {{", sname);
    if let Some(start) = shim.find(&needle_u) {
        if let Some(end_rel) = shim[start..].find("};") {
            let e = start + end_rel;
            let mut ns = String::new();
            ns.push_str(&shim[..e]);
            ns.push_str("    "); ns.push_str(&decl); ns.push('\n');
            ns.push_str(&shim[e..]);
            *shim = ns;
            return true;
        }
    }
    false
}

fn ensure_struct(shim: &mut String, sname: &str, all_members: &BTreeMap<String, String>) -> bool {
    if shim.contains(&format!("struct {} {{", sname)) { return false; }
    let mut st = format!("\nstruct {} {{\n", sname);
    for (m, ty) in all_members {
        st.push_str(&format!("    {}\n", format_member_decl(ty, m, sname)));
    }
    if all_members.is_empty() { st.push_str("    unsigned long __cyfw_pad;\n"); }
    st.push_str("};\n");
    shim.push_str(&st);
    true
}

fn replace_member_decl(shim: &mut String, member: &str, raw_ty: &str) -> bool {
    // Only rewrite declarations in the generated slice-shim area after the
    // frozen base shim guard, leaving the base kernel shim untouched.
    let marker = "/* cyfw_synth_generated */";
    let Some(mpos) = shim.find(marker) else { return false; };
    let mut out = String::new();
    out.push_str(&shim[..mpos]);
    let mut rest = &shim[mpos..];
    let mut changed = false;
    let mut search = 0usize;
    // Process struct blocks in the generated area.
    let bytes = rest.as_bytes().to_vec();
    let mut outtail = String::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if rest[i..].starts_with("struct ") {
            let after = &rest[i + 7..];
            let name_end = after.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map(|x| i + 7 + x).unwrap_or(rest.len());
            let sname = &rest[i + 7..name_end];
            if let Some(brace_rel) = rest[name_end..].find('{') {
                let bopen = name_end + brace_rel;
                if let Some(close_rel) = rest[bopen..].find("};" ) {
                    let bend = bopen + close_rel + 2;
                    let block = &rest[i..bend];
                    let needle_suffixes = [format!(" {};", member), format!(" {}[", member), format!("(*{} )", member)];
                    let mut newblock = String::new();
                    let mut block_changed = false;
                    for line in block.lines() {
                        let t = line.trim();
                        if needle_suffixes.iter().any(|s| t.ends_with(s) || t.contains(s)) {
                            let lead = line[..line.len() - line.trim_start().len()].to_string();
                            newblock.push_str(&lead);
                            newblock.push_str(&format_member_decl(raw_ty, member, sname));
                            newblock.push('\n');
                            block_changed = true;
                            changed = true;
                        } else {
                            newblock.push_str(line);
                            newblock.push('\n');
                        }
                    }
                    if block_changed {
                        outtail.push_str(&newblock);
                    } else {
                        outtail.push_str(block);
                    }
                    i = bend;
                    continue;
                }
            }
        }
        outtail.push(bytes[i] as char);
        i += 1;
    }
    let _ = (search, &mut search);
    out.push_str(&outtail);
    *shim = out;
    changed
}

fn diag_src_line(line: &str, src: &str) -> String {
    if let Some(ep) = line.find(": error:") {
        let prefix = &line[..ep];
        let parts: Vec<&str> = prefix.rsplit(':').collect();
        if parts.len() >= 2 {
            if let Ok(n) = parts[1].parse::<usize>() {
                if n >= 1 {
                    if let Some(l) = src.lines().nth(n - 1) { return l.to_string(); }
                }
            }
        }
    }
    String::new()
}

fn retype_member(shim: &mut String, member_types: &mut BTreeMap<String, String>, member: &str, raw: &str) -> bool {
    if member.is_empty() || member == "self" || member == "v" { return false; }
    member_types.insert(member.to_string(), raw.to_string());
    replace_member_decl(shim, member, raw)
}

fn enhance_for_member_error(shim: &mut String, member_types: &mut BTreeMap<String, String>, cur: &str, src_line: &str, raw: &str, want_after: char) -> bool {
    let mut changed = false;
    let bytes = src_line.as_bytes();
    let mut i = 0usize;
    while i + 2 < bytes.len() {
        if bytes[i] == b'-' && bytes[i + 1] == b'>' || bytes[i] == b'.' {
            let mut j = i + if bytes[i] == b'.' { 1 } else { 2 };
            while j < bytes.len() && bytes[j].is_ascii_whitespace() { j += 1; }
            let st = j;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') { j += 1; }
            if j > st {
                let m = &src_line[st..j];
                let mut k = j;
                while k < bytes.len() && bytes[k].is_ascii_whitespace() { k += 1; }
                let ok = if want_after == '.' {
                    k < bytes.len() && bytes[k] == b'.'
                } else if want_after == 'p' {
                    k + 1 < bytes.len() && bytes[k] == b'-' && bytes[k + 1] == b'>'
                } else if want_after == 'a' {
                    k < bytes.len() && bytes[k] == b'['
                } else if want_after == 'f' {
                    k < bytes.len() && bytes[k] == b'('
                } else { false };
                if ok && retype_member(shim, member_types, m, raw) { changed = true; }
                i = j;
                continue;
            }
        }
        if i + 1 < bytes.len() && bytes[i] == b'.' { i += 1; continue; }
        i += 1;
    }
    let _ = cur;
    changed
}

fn synthesize_slice_shim(base: &str, body: &str, fname: &str, slice_path: &Path, case_dir: &Path) -> (String, bool, String, usize) {
    let guard_end = "#endif /* CY_FW_LINUX_KERNEL_SHIM_H */";
    let mut shim = if let Some(p) = base.rfind(guard_end) {
        format!("{}\n/* cyfw_synth_generated */\n", &base[..p])
    } else {
        format!("{}\n/* cyfw_synth_generated */\n", base)
    };
    // Value-chain cells let arbitrary `a.b.c` chains type-check without
    // assuming the real kernel struct layout. Deeper chains fall back to a scalar.
    shim.push_str("struct cyfw_v0 { unsigned long v; };\nstruct cyfw_v1 { unsigned long v; struct cyfw_v0 f2; };\nstruct cyfw_v2 { unsigned long v; struct cyfw_v1 f2; };\nstruct cyfw_v3 { unsigned long v; struct cyfw_v2 f2; };\nstruct cyfw_any { struct cyfw_any *self; unsigned long v; };\n");
    shim.push_str("#define fallthrough do {} while (0)\n#define __fallthrough do {} while (0)\n");
    let mut added_types: BTreeSet<String> = BTreeSet::new();
    let mut added_macros: BTreeSet<String> = BTreeSet::new();
    let mut added_globals: BTreeSet<String> = BTreeSet::new();
    let usage = analyze_member_usage(body);
    let mut member_types: BTreeMap<String, String> = BTreeMap::new();
    for (m, u) in &usage { member_types.insert(m.clone(), raw_member_type(u)); }
    // Switch/case labels are required to be integer constant expressions. Use
    // unique constants (not zeroed globals) so duplicate case values cannot fail.
    {
        let masked = mask_c(body);
        let bytes = masked.as_slice();
        let mut i = 0usize;
        let mut in_case = false;
        let mut next_idx: u32 = 1;
        while i < bytes.len() {
            if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
                let st = i; i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') { i += 1; }
                let tok = String::from_utf8_lossy(&bytes[st..i]).to_string();
                if tok == "case" { in_case = true; continue; }
                if in_case && tok != "sizeof" && tok != "enum" && tok != "unsigned" && tok != "long" && tok != "int" {
                    if added_macros.insert(tok.clone()) {
                        let val = if next_idx < 62 { 1u64 << next_idx } else { 0x70000000u64 + next_idx as u64 };
                        shim.push_str(&format!("#define {} {}UL\n", tok, val));
                        next_idx += 1;
                    }
                }
            } else {
                if in_case && (bytes[i] == b':' || bytes[i] == b';') { in_case = false; }
                i += 1;
            }
        }
    }
    let src_text = fs::read_to_string(slice_path).unwrap_or_default();
    let mut last_err = String::new();
    let mut clean = false;
    let mut iterations = 0usize;
    for it in 0..12 {
        iterations = it + 1;
        let shim_path = case_dir.join(format!("{}_shim.h", fname));
        let _ = fs::write(&shim_path, &shim);
        let out = Command::new("clang")
            .args(["-std=gnu11", "-fsyntax-only", "-w", "-Wno-error=int-conversion", "-Wno-error=incompatible-function-pointer-types", "-Wno-error=incompatible-pointer-types", "-Wno-error=return-type", "-ferror-limit=80", "-I"])
            .arg(case_dir).arg(slice_path).output();
        match out {
            Ok(o) => {
                last_err = String::from_utf8_lossy(&o.stderr).to_string();
                if o.status.success() { clean = true; break; }
            }
            Err(e) => { last_err = format!("clang spawn failed: {e}"); break; }
        }
        let errs = parse_errors(&last_err);
        if errs.is_empty() { break; }
        let mut changed = false;
        for line in &errs {
            let src_line = diag_src_line(line, &src_text);
            if let Some(pos) = line.find("unknown type name '") {
                let rest = &line[pos + "unknown type name '".len()..];
                if let Some(end) = rest.find('\'') {
                    let raw = &rest[..end];
                    if let Some(sname) = raw.strip_prefix("struct ").or_else(|| raw.strip_prefix("union ")) {
                        if sname.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                            if ensure_struct(&mut shim, sname, &member_types) { changed = true; }
                        }
                    } else if let Some(ename) = raw.strip_prefix("enum ") {
                        if ename.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && added_types.insert(format!("enum:{}", ename)) {
                            shim.push_str(&format!("enum {} {{ CYFW_ENUM_{}_0 = 0 }};\n", ename, ename)); changed = true;
                        }
                    } else if raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                        && !added_types.contains(raw) && raw != fname {
                        shim.push_str(&format!("typedef unsigned long {};\n", raw));
                        added_types.insert(raw.to_string()); changed = true;
                    }
                }
            } else if let Some(pos) = line.find("use of undeclared identifier '") {
                let rest = &line[pos + "use of undeclared identifier '".len()..];
                if let Some(end) = rest.find('\'') {
                    let raw = &rest[..end];
                    if raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && raw != fname {
                        let upper = raw.chars().all(|c| !c.is_ascii_lowercase());
                        if upper {
                            if added_macros.insert(raw.to_string()) {
                                shim.push_str(&format!("#define {} 0UL\n", raw)); changed = true;
                            }
                        } else if added_globals.insert(raw.to_string()) {
                            shim.push_str(&format!("static unsigned long {} = 0;\n", raw)); changed = true;
                        }
                    }
                }
            } else if let Some(pos) = line.find("call to undeclared function '").or_else(|| line.find("call to undeclared library function '")) {
                let pat = if line[pos..].starts_with("call to undeclared library") { "call to undeclared library function '" } else { "call to undeclared function '" };
                let rest = &line[pos + pat.len()..];
                if let Some(end) = rest.find('\'') {
                    let raw = &rest[..end];
                    if raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && raw != fname
                        && added_macros.insert(raw.to_string()) {
                        shim.push_str(&format!("#define {}(...) 0UL\n", raw)); changed = true;
                    }
                }
            } else if line.contains("no member named '") {
                let m = line.find("no member named '").and_then(|p| {
                    let rest = &line[p + "no member named '".len()..];
                    rest.find('\'').map(|e| rest[..e].to_string())
                });
                let sname = line.find("in 'struct ").and_then(|p| {
                    let rest = &line[p + "in 'struct ".len()..];
                    rest.find('\'').map(|e| rest[..e].to_string())
                }).or_else(|| line.find("in 'union ").and_then(|p| {
                    let rest = &line[p + "in 'union ".len()..];
                    rest.find('\'').map(|e| rest[..e].to_string())
                }));
                if let (Some(m), Some(s)) = (m, sname) {
                    if m.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                        let ty = member_types.get(&m).cloned().unwrap_or_else(|| "unsigned long".into());
                        member_types.entry(m.clone()).or_insert_with(|| ty.clone());
                        if add_struct_member(&mut shim, &s, &m, &ty) { changed = true; }
                        else if !shim.contains(&format!("struct {} {{", s)) {
                            let mut one = member_types.clone();
                            one.entry(m).or_insert(ty);
                            if ensure_struct(&mut shim, &s, &one) { changed = true; }
                        }
                    }
                }
            } else if line.contains("is not a structure or union") {
                if enhance_for_member_error(&mut shim, &mut member_types, "", &src_line, "VAL", '.') { changed = true; }
            } else if line.contains("is not a pointer") {
                if enhance_for_member_error(&mut shim, &mut member_types, "", &src_line, "struct cyfw_any *", 'p') { changed = true; }
            } else if line.contains("is a pointer; did you mean to use '->'") {
                if enhance_for_member_error(&mut shim, &mut member_types, "", &src_line, "VAL", '.') { changed = true; }
            } else if line.contains("is not a function or function pointer") {
                if enhance_for_member_error(&mut shim, &mut member_types, "", &src_line, "FNPTR", 'f') { changed = true; }
            } else if line.contains("subscripted value is not an array") {
                // Determine array element kind from text after the brackets.
                let raw = if let Some(b) = src_line.find(']') {
                    let after = src_line[b + 1..].trim_start();
                    if after.starts_with("->") { "ARRPTR" } else if after.starts_with('.') { "ARRVAL" } else { "ARRSCALAR" }
                } else { "ARRSCALAR" };
                if enhance_for_member_error(&mut shim, &mut member_types, "", &src_line, raw, 'a') { changed = true; }
                // Plain (non-member) global array identifier: replace scalar stub with array.
                let sb = src_line.as_bytes();
                let mut ci = 0usize;
                while ci < sb.len() {
                    if sb[ci].is_ascii_alphabetic() || sb[ci] == b'_' {
                        let st = ci; ci += 1;
                        while ci < sb.len() && (sb[ci].is_ascii_alphanumeric() || sb[ci] == b'_') { ci += 1; }
                        let mut k = ci;
                        while k < sb.len() && sb[k].is_ascii_whitespace() { k += 1; }
                        if k < sb.len() && sb[k] == b'[' {
                            let cand = &src_line[st..ci];
                            let prev = src_line[..st].trim_end();
                            if !prev.ends_with("->") && !prev.ends_with('.') && added_globals.contains(cand) {
                                let old = format!("static unsigned long {} = 0;", cand);
                                let new = format!("static unsigned long {}[64] = {{0}};", cand);
                                if shim.contains(&old) { let snapshot = shim.clone(); let replaced = snapshot.replace(&old, &new); shim.clear(); shim.push_str(&replaced); changed = true; }
                            }
                        }
                    } else { ci += 1; }
                }
            } else if line.contains("expected ';' after expression") || line.contains("expected expression") {
                // Missing macro statement: infer identifier before '(' on source line.
                if let Some(op) = src_line.find('(') {
                    let id: String = src_line[..op].trim().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                    if !id.is_empty() && id.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false)
                        && !added_macros.contains(&id) && id != fname {
                        if added_macros.insert(id.clone()) {
                            shim.push_str(&format!("#define {}(...) do {{}} while (0)\n", id));
                            changed = true;
                        }
                    }
                }
            }
            // Incomplete struct/union/enum types from any diagnostic form.
            if line.contains("incomplete") || line.contains("unknown type name") {
                let mut found = false;
                for kw in ["'struct ", "'union ", "'const struct ", "'const union ", "'enum ", "'const enum "] {
                    if let Some(p) = line.find(kw) {
                        let rest = &line[p + kw.len()..];
                        if let Some(e) = rest.find('\'') {
                            let s = &rest[..e];
                            if s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                                if kw.contains("enum") {
                                    if added_types.insert(format!("enum:{}", s)) {
                                        shim.push_str(&format!("enum {} {{ CYFW_ENUM_{}_0 = 0 }};\n", s, s)); changed = true;
                                    }
                                } else if ensure_struct(&mut shim, s, &member_types) { changed = true; }
                                found = true;
                            }
                        }
                        if found { break; }
                    }
                }
            }
        }
        if !changed { break; }
    }
    shim.push_str("\n#endif /* CY_FW_LINUX_KERNEL_SHIM_H */\n");
    (shim, clean, last_err, iterations)
}

fn ast_dump_summary(root: &Path, case: &str, target: &Path, gen: &Path) -> (bool, usize, usize, u64, String) {
    let synth = gen.join("synth.h");
    let shim_src = gen.join("linux_kernel_shim.h");
    if !synth.exists() && shim_src.exists() { let _ = fs::copy(&shim_src, &synth); }
    let ast_path = root.join("build/ast").join(format!("{case}.json"));
    let err_path = root.join("build/ast").join(format!("{case}.err"));
    let _ = fs::create_dir_all(root.join("build/ast"));
    let f = match fs::File::create(&ast_path) { Ok(f) => f, Err(e) => return (false, 0, 0, 0, format!("create failed: {e}")) };
    let ef = match fs::File::create(&err_path) { Ok(f) => f, Err(e) => return (false, 0, 0, 0, format!("create err failed: {e}")) };
    let cmd = Command::new("clang")
        .args(["-Xclang", "-ast-dump=json", "-fsyntax-only", "-w", "-include"])
        .arg(&synth).arg("-I").arg(gen.join("inc")).arg(target)
        .stdout(Stdio::from(f)).stderr(Stdio::from(ef)).output();
    if let Err(e) = cmd { return (false, 0, 0, 0, format!("clang ast spawn failed: {e}")); }
    let bytes = fs::metadata(&ast_path).map(|m| m.len()).unwrap_or(0);
    let mut content = Vec::new();
    if let Ok(mut f) = fs::File::open(&ast_path) { let _ = f.read_to_end(&mut content); }
    let s = String::from_utf8_lossy(&content);
    let ast_ok = s.contains("\"kind\": \"TranslationUnitDecl\"");
    let funcs = s.matches("\"kind\": \"FunctionDecl\"").count();
    let err_s = fs::read_to_string(&err_path).unwrap_or_default();
    let errs = parse_errors(&err_s).len();
    let first_err = err_s.lines().find(|l| l.contains("error:")).unwrap_or("").to_string();
    let _ = fs::remove_file(&ast_path);
    let _ = fs::remove_file(&err_path);
    (ast_ok, funcs, errs, bytes, first_err)
}

fn main() {
    let argv: Vec<String> = env::args().collect();
    if argv.get(1).map(|s| s == "--extract").unwrap_or(false) {
        // --extract <root> <src_file> <fn_name> <out_slice> <out_shim_dir>
        // Used by the scorer after unlock to extract one reproducer function
        // from the unmodified post-fix C with the identical blind slicer.
        if argv.len() < 7 {
            eprintln!("usage: cy_fw_slice --extract <root> <src_file> <fn> <out_slice> <out_shim_dir>");
            std::process::exit(2);
        }
        let root = PathBuf::from(&argv[2]);
        let src_file = PathBuf::from(&argv[3]);
        let fn_name = argv[4].clone();
        let out_slice = PathBuf::from(&argv[5]);
        let out_shim_dir = PathBuf::from(&argv[6]);
        let base_shim = fs::read_to_string(root.join("shims/linux_kernel_shim.h")).expect("base shim");
        let src = fs::read_to_string(&src_file).expect("post-fix source");
        let funcs = raw_functions(&src);
        let Some(f) = funcs.iter().find(|f| f.name == fn_name) else {
            eprintln!("extract: function {} not found in {}", fn_name, src_file.display());
            std::process::exit(3);
        };
        let _ = fs::create_dir_all(out_slice.parent().unwrap_or(Path::new(".")));
        let _ = fs::create_dir_all(&out_shim_dir);
        let content = format!("#include \"{}_shim.h\"\n{}", fn_name, f.text);
        fs::write(&out_slice, &content).expect("write extracted slice");
        let (shim, syntax_clean, _last_err, iterations) =
            synthesize_slice_shim(&base_shim, &f.body, &fn_name, &out_slice, &out_shim_dir);
        fs::write(out_shim_dir.join(format!("{}_shim.h", fn_name)), &shim).expect("write extracted shim");
        eprintln!("extract {} -> {} syntax_clean={} iter={}", fn_name, out_slice.display(), syntax_clean, iterations);
        return;
    }
    let root = PathBuf::from(env::args().nth(1).unwrap_or_else(|| ".".into()));
    let only: Option<String> = env::args().nth(2);
    let base_shim = fs::read_to_string(root.join("shims/linux_kernel_shim.h")).expect("base shim");
    let mut cases = list_cases(&root);
    if let Some(o) = &only { cases.retain(|c| c == o); }
    fs::create_dir_all(root.join("slices")).ok();
    fs::create_dir_all(root.join("shims/slices")).ok();
    fs::create_dir_all(root.join("build/slices_obj")).ok();
    let mut total_sel = 0usize; let mut total_compiled = 0usize;

    for case in &cases {
        let t0 = Instant::now();
        let target = match find_target(&root, case) { Some(t) => t, None => continue };
        let gen = root.join("shims/generated").join(case);
        let (ast_ok, ast_funcs, ast_errs, ast_bytes, ast_first_err) = ast_dump_summary(&root, case, &target, &gen);
        let src = fs::read_to_string(&target).unwrap_or_default();
        let mut funcs = raw_functions(&src);
        let raw_function_definitions = funcs.len();
        // Rank: relevance score desc, then smaller body first for tractable lifting.
        funcs.sort_by(|a, b| {
            b.score.cmp(&a.score)
                .then((a.end_byte - a.start_byte).cmp(&(b.end_byte - b.start_byte)))
                .then(a.name.cmp(&b.name))
        });
        // Exhaustive mode: zero per-case cap. Extract every unique function
        // symbol definition in the frozen translation unit; alternate #ifdef
        // definitions with the same symbol are counted explicitly.
        let mut seen_names: BTreeSet<String> = BTreeSet::new();
        let mut selected: Vec<RawFunc> = Vec::new();
        let mut duplicate_alternates: Vec<String> = Vec::new();
        for f in funcs {
            if seen_names.insert(f.name.clone()) { selected.push(f); }
            else { duplicate_alternates.push(f.name.clone()); }
        }
        let case_slice_dir = root.join("slices").join(case);
        let case_shim_dir = root.join("shims/slices").join(case);
        let obj_dir = root.join("build/slices_obj").join(case);
        let _ = fs::create_dir_all(&case_slice_dir);
        let _ = fs::create_dir_all(&case_shim_dir);
        let _ = fs::create_dir_all(&obj_dir);
        let mut rows = Vec::new();
        let mut compiled = 0usize;
        for f in &selected {
            total_sel += 1;
            let slice_path = case_slice_dir.join(format!("{}.c", f.name));
            let shim_path = case_shim_dir.join(format!("{}_shim.h", f.name));
            // Raw exact verbatim span from frozen, preceded only by the slice shim include.
            let content = format!("#include \"{}_shim.h\"\n{}", f.name, f.text);
            fs::write(&slice_path, &content).ok();
            let slice_sha = sha256(content.as_bytes());
            let (shim, syntax_clean, last_err, iterations) =
                synthesize_slice_shim(&base_shim, &f.body, &f.name, &slice_path, &case_shim_dir);
            fs::write(&shim_path, &shim).ok();
            // Real sanitizer object compile.
            let obj = obj_dir.join(format!("{}.o", f.name));
            let st = Command::new("clang")
                .args(["-std=gnu11", "-fsanitize=address,undefined", "-fno-omit-frame-pointer",
                       "-Wall", "-Wextra", "-w", "-Wno-error=int-conversion", "-Wno-error=incompatible-function-pointer-types", "-Wno-error=incompatible-pointer-types", "-Wno-error=return-type", "-I"])
                .arg(&case_shim_dir).args(["-c"]).arg(&slice_path).arg("-o").arg(&obj).output();
            let (compile_ok, final_err) = match st {
                Ok(o) if o.status.success() => (true, String::new()),
                Ok(o) => {
                    let e = String::from_utf8_lossy(&o.stderr);
                    (false, e.lines().find(|l| l.contains("error:")).unwrap_or("compile failed").to_string())
                }
                Err(e) => (false, format!("clang compile spawn failed: {e}")),
            };
            if compile_ok { compiled += 1; total_compiled += 1; }
            let err_sample = if syntax_clean { String::new() } else {
                parse_errors(&last_err).first().cloned().unwrap_or_else(|| "syntax-only failed".into())
            };
            let err_for_report = if !compile_ok { final_err.clone() } else if !syntax_clean { err_sample.clone() } else { String::new() };
            let (err_file, err_line, err_token, ast_kind) = if err_for_report.is_empty() {
                (String::new(), 0usize, String::new(), String::new())
            } else {
                diag_fields(&err_for_report, &slice_path.strip_prefix(&root).unwrap_or(&slice_path).display().to_string())
            };
            rows.push(format!(
                "{{\"name\": \"{}\", \"start_line\": {}, \"end_line\": {}, \"slice_lines\": {}, \"sha256\": \"{}\", \"slice_path\": \"{}\", \"shim_path\": \"{}\", \"syntax_clean\": {}, \"iterations\": {}, \"compile_ok\": {}, \"error\": \"{}\", \"error_file\": \"{}\", \"error_line\": {}, \"error_token\": \"{}\", \"ast_node_kind\": \"{}\", \"score\": {}, \"categories\": [{}]}}",
                json_escape(&f.name), f.start_line, f.end_line, f.end_line - f.start_line + 1,
                slice_sha, slice_path.strip_prefix(&root).unwrap_or(&slice_path).display(),
                shim_path.strip_prefix(&root).unwrap_or(&shim_path).display(),
                syntax_clean, iterations, compile_ok, json_escape(&err_for_report), json_escape(&err_file), err_line, json_escape(&err_token), json_escape(&ast_kind), f.score,
                f.categories.iter().map(|c| format!("\"{}\"", c)).collect::<Vec<_>>().join(", ")
            ));
            eprintln!("slice {} {} compile_ok={} iter={} err={}", case, f.name, compile_ok, iterations, err_for_report.chars().take(140).collect::<String>());
        }
        let report = format!(
            "{{\n  \"schema\": \"cyfw.slice/1\",\n  \"case_id\": \"{}\",\n  \"target\": \"{}\",\n  \"ast_dump_ok\": {},\n  \"ast_function_decls\": {},\n  \"ast_errors\": {},\n  \"ast_bytes\": {},\n  \"ast_first_error\": \"{}\",\n  \"selected_functions\": {},\n  \"compiled_functions\": {},\n  \"raw_function_definitions\": {},\n  \"duplicate_symbol_alternates_skipped\": {},\n  \"duplicate_symbols\": [{}],\n  \"functions\": [{}],\n  \"wall_seconds\": {:.3}\n}}\n",
            case, target.strip_prefix(&root).unwrap_or(&target).display(), ast_ok, ast_funcs,
            ast_errs, ast_bytes, json_escape(&ast_first_err), selected.len(), compiled,
            raw_function_definitions, duplicate_alternates.len(),
            duplicate_alternates.iter().map(|n| format!("\"{}\"", json_escape(n))).collect::<Vec<_>>().join(", "),
            rows.join(",\n    "), t0.elapsed().as_secs_f64()
        );
        fs::write(root.join("manifests").join(format!("{case}.slice.json")), report).ok();
        eprintln!("slice case {} selected={} compiled={} {:.2}s", case, selected.len(), compiled, t0.elapsed().as_secs_f64());
    }
    eprintln!("cy_fw_slice complete: {} selected, {} compiled across {} cases", total_sel, total_compiled, cases.len());
}
