//! cy_fw_lift — mechanical pointer-to-state / MMIO / barrier / switch desugarer
//! and verified coyote-apple port lifter over verbatim frozen slices.
//! Unsupported control flow (goto/while/do) fails closed with a diagnostic.
//!
//! Reads manifests/<case>.slice.json, slices/ and shims/slices/ only.
//! Never reads ground_truth/ and never modifies frozen/.
//! Emits src/<case>/<function>.cy only for functions whose real frozen
//! statements were mechanically lowered into scalar state transitions and
//! accepted by coyote-apple port + check + caps + revcheck --tol 0.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn coyote_bin(root: &Path) -> String {
    env::var("COYOTE_APPLE_BIN").unwrap_or_else(|_| {
        root.parent()
            .map(|p| p.join("target/release/coyote-apple"))
            .unwrap_or_else(|| PathBuf::from("target/release/coyote-apple"))
            .to_string_lossy()
            .to_string()
    })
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

fn sha256(data: &[u8]) -> String {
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
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes([chunk[4*i], chunk[4*i+1], chunk[4*i+2], chunk[4*i+3]]); }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d) = (h[0], h[1], h[2], h[3]);
        let (mut e, mut f, mut g, mut hh) = (h[4], h[5], h[6], h[7]);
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

fn is_ident_start(b: u8) -> bool { b.is_ascii_alphabetic() || b == b'_' }
fn is_ident_char(b: u8) -> bool { b.is_ascii_alphanumeric() || b == b'_' }
fn sanitize(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

fn find_matching(masked: &[u8], open: usize, op: u8, cl: u8) -> Option<usize> {
    let mut d = 0i32;
    let mut i = open;
    while i < masked.len() {
        if masked[i] == op { d += 1; }
        if masked[i] == cl { d -= 1; if d == 0 { return Some(i); } }
        i += 1;
    }
    None
}

fn split_top(s: &str) -> Vec<String> {
    let masked = mask_c(s);
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut d = 0i32;
    for (i, &c) in masked.iter().enumerate() {
        match c {
            b'(' | b'[' | b'{' => d += 1,
            b')' | b']' | b'}' => d -= 1,
            b',' if d == 0 => { out.push(s[start..i].trim().to_string()); start = i + 1; }
            _ => {}
        }
    }
    let last = s[start..].trim().to_string();
    if !last.is_empty() || !out.is_empty() { out.push(last); }
    out
}

#[derive(Clone)]
struct Param { name: String, prefix: String, scalar_ty: String, is_ptr: bool }

struct SliceSig {
    name: String,
    ret_void: bool,
    params: Vec<Param>,
}

fn parse_signature(func: &str) -> Result<(SliceSig, String), String> {
    let masked = mask_c(func);
    let brace = masked.iter().position(|&b| b == b'{').ok_or("no function body")?;
    let lp = masked[..brace].iter().position(|&b| b == b'(').ok_or("no parameter list")?;
    let rp = find_matching(&masked, lp, b'(', b')').ok_or("unmatched parameter paren")?;
    let header = func[..lp].trim();
    let name = header.split_whitespace().last().unwrap_or("").to_string();
    if name.is_empty() { return Err("empty function name".into()); }
    let mut ret = header[..header.len().saturating_sub(name.len())].trim().to_string();
    for q in ["static", "inline", "__init", "__exit", "noinline", "__always_inline", "__maybe_unused", "__must_check"] {
        ret = ret.replace(q, " ");
    }
    // strip __attribute__((...))
    while let Some(p) = ret.find("__attribute__") {
        if let Some(op) = ret[p..].find('(') {
            let abs = p + op;
            if let Some(cl) = find_matching(&mask_c(&ret), abs, b'(', b')') {
                ret.replace_range(p..=cl, " ");
            } else { break; }
        } else { break; }
    }
    let ret_clean = ret.split_whitespace().collect::<Vec<_>>().join(" ");
    let ret_void = ret_clean == "void" || ret_clean.is_empty();
    let inside = func[lp + 1..rp].trim();
    let mut params = Vec::new();
    if !inside.is_empty() && inside != "void" {
        for p in split_top(inside) {
            let p = p.trim();
            if p.is_empty() { continue; }
            if p.contains("(*") || p.contains("(*") || (p.contains('(') && p.contains('*')) {
                return Err(format!("function_pointer_param:{}", p.chars().take(60).collect::<String>()));
            }
            let is_ptr = p.contains('*') || p.contains('[');
            let names: Vec<String> = {
                let mut v = Vec::new();
                let b = p.as_bytes();
                let mut i = 0;
                while i < b.len() {
                    if is_ident_start(b[i]) {
                        let st = i; i += 1;
                        while i < b.len() && is_ident_char(b[i]) { i += 1; }
                        v.push(p[st..i].to_string());
                    } else { i += 1; }
                }
                v
            };
            let pname = names.last().cloned().ok_or_else(|| format!("cannot parse param: {p}"))?;
            if is_ptr {
                let prefix = sanitize(&pname);
                params.push(Param { name: pname, prefix, scalar_ty: "int64_t".into(), is_ptr: true });
            } else {
                if p.contains("struct ") || p.contains("union ") {
                    return Err(format!("struct_by_value_param:{}", p.chars().take(50).collect::<String>()));
                }
                params.push(Param { name: pname, prefix: String::new(), scalar_ty: "int64_t".into(), is_ptr: false });
            }
        }
    }
    let body_open = brace;
    let body_close = find_matching(&masked, body_open, b'{', b'}').ok_or("unmatched body brace")?;
    let body = func[body_open + 1..body_close].to_string();
    Ok((SliceSig { name, ret_void, params }, body))
}

#[derive(Clone, Default)]
struct Ctx {
    fields: Vec<String>,
    field_set: BTreeSet<String>,
    ptr_fields: BTreeSet<String>,
    aliases: BTreeMap<String, String>,
    ops: Vec<Op>,
    mmio_in: usize,
    mmio_out: usize,
    dma_next: usize,
    ext_next: usize,
    dma_live: Vec<usize>,
}

#[derive(Clone)]
struct Op { kind: String, field: String, detail: String }

impl Ctx {
    fn add_field(&mut self, f: &str) {
        if self.field_set.insert(f.to_string()) { self.fields.push(f.to_string()); }
    }
    fn add_ptr_field(&mut self, f: &str) {
        self.add_field(f);
        self.ptr_fields.insert(f.to_string());
    }
    fn op(&mut self, kind: &str, field: &str, detail: &str) {
        self.ops.push(Op { kind: kind.into(), field: field.into(), detail: detail.into() });
    }
}

fn is_known_type_prefix(s: &str) -> bool {
    let t = s.trim_start();
    let first = t.split_whitespace().next().unwrap_or("");
    let first = first.trim_matches(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
    ["struct", "union", "enum", "u8", "u16", "u32", "u64", "s8", "s16", "s32", "s64",
     "__u8", "__u16", "__u32", "__u64", "__s8", "__s16", "__s32", "__s64",
     "__le16", "__le32", "__le64", "__be16", "__be32", "__be64", "uint8_t", "uint16_t",
     "uint32_t", "uint64_t", "int8_t", "int16_t", "int32_t", "int64_t", "uint", "ulong",
     "size_t", "ssize_t", "dma_addr_t", "phys_addr_t", "resource_size_t", "irqreturn_t",
     "ktime_t", "gfp_t", "loff_t", "bool", "_Bool", "unsigned", "signed", "int", "long",
     "short", "char", "void", "const", "volatile", "static", "u32", "u8", "u16", "u64"].contains(&first)
}

fn resolve_alias_from_init(init: &str, ctx: &Ctx) -> Result<String, String> {
    let masked = mask_c(init);
    let b = init.as_bytes();
    // Address-of a known flattened field: &alias->a.b or &alias->a
    if let Some(amp) = masked.iter().position(|&c| c == b'&') {
        let rest = init[amp + 1..].trim();
        let rb = rest.as_bytes();
        let mut i = 0;
        while i < rb.len() && rb[i].is_ascii_whitespace() { i += 1; }
        let st = i;
        while i < rb.len() && is_ident_char(rb[i]) { i += 1; }
        let base = &rest[st..i];
        if let Some(pref) = ctx.aliases.get(base) {
            let mut parts: Vec<String> = Vec::new();
            loop {
                let rem = rest[i..].trim_start();
                if rem.starts_with("->") || rem.starts_with('.') {
                    let adv = if rem.starts_with("->") { 2 } else { 1 };
                    let rem2 = rem[adv..].trim_start();
                    let r2 = rem2.as_bytes();
                    let mut k = 0; while k < r2.len() && is_ident_char(r2[k]) { k += 1; }
                    if k == 0 { break; }
                    parts.push(sanitize(&rem2[..k]));
                    // advance i to end of consumed text in rest
                    let consumed = (rest.len() - rem.len()) + adv + (rem2.len() - rem2[k..].len());
                    i = consumed;
                    continue;
                }
                break;
            }
            if !parts.is_empty() {
                return Ok(format!("{}__{}", pref, parts.join("__")));
            }
            return Ok(pref.clone());
        }
        return Err(format!("unresolved_address_of_pointer:{}", rest.chars().take(50).collect::<String>()));
    }
    // Otherwise choose first identifier that is a known pointer alias/param.
    let base = init;
    let bb = base.as_bytes();
    let mut i = 0;
    while i < bb.len() {
        if is_ident_start(bb[i]) {
            let st = i; i += 1;
            while i < bb.len() && is_ident_char(bb[i]) { i += 1; }
            let id = &base[st..i];
            if let Some(pref) = ctx.aliases.get(id) {
                return Ok(pref.clone());
            }
        } else { i += 1; }
    }
    Err(format!("unresolved_pointer_initializer:{}", init.lines().next().unwrap_or("").chars().take(60).collect::<String>()))
}

fn remove_pointer_locals(body: &str, ctx: &mut Ctx) -> Result<String, String> {
    let masked = mask_c(body);
    let mut out = String::new();
    let mut i = 0usize;
    let mut last = 0usize;
    let mut paren = 0i32;
    while i < masked.len() {
        let c = masked[i];
        if c == b'(' { paren += 1; }
        if c == b')' { paren -= 1; }
        if paren == 0 && (c == b';' || c == b'{' || c == b'}') {
            let chunk = &body[last..i];
            let term = c as char;
            let trim = chunk.trim();
            let mut removed = false;
            if term == ';' && !trim.is_empty() && is_known_type_prefix(trim) {
                // pointer declaration: star before '=' and no '(' before star
                let eq = trim.find('=');
                let star = trim.find('*');
                let paren_pos = trim.find('(');
                let lp = paren_pos.unwrap_or(usize::MAX);
                if let Some(st) = star {
                    if st < lp && eq.map(|e| st < e).unwrap_or(true) {
                        if trim.contains('[') && !trim.contains("(*") {
                            // local array of structs/pointers not supported
                            return Err("local_array_unsupported".into());
                        }
                        let lhs = &trim[..eq.unwrap_or(trim.len() - 1)];
                        if lhs.matches('*').count() > 1 {
                            return Err("double_pointer_local_unsupported".into());
                        }
                        let after_star = lhs[st + 1..].trim();
                        let name: String = after_star.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                        if name.is_empty() { return Err("bad_pointer_local_name".into()); }
                        if let Some(e) = eq {
                            let init = trim[e + 1..].trim_end_matches(';').trim();
                            if init.is_empty() || init == "NULL" || init == "0" || init == "(void *)0" {
                                ctx.aliases.insert(name.clone(), sanitize(&name));
                                removed = true;
                            } else {
                                let pref = resolve_alias_from_init(init, ctx)?;
                                ctx.aliases.insert(name, pref);
                                removed = true;
                            }
                        } else {
                            ctx.aliases.insert(name.clone(), sanitize(&name));
                            removed = true;
                        }
                    }
                }
                if !removed && term == ';' && trim.contains('[') && (trim.starts_with("struct ") || trim.starts_with("union ")) {
                    return Err("local_array_unsupported".into());
                }
            }
            if !removed { out.push_str(chunk); }
            out.push(term);
            last = i + 1;
        }
        i += 1;
    }
    if last < body.len() { out.push_str(&body[last..]); }
    Ok(out)
}

fn replace_member_chains(code: &str, ctx: &mut Ctx) -> Result<String, String> {
    let masked = mask_c(code);
    let mut out = String::new();
    let mut i = 0usize;
    while i < masked.len() {
        if is_ident_start(masked[i]) {
            let st = i; i += 1;
            while i < masked.len() && is_ident_char(masked[i]) { i += 1; }
            let ident = &code[st..i];
            if ident == "s" { out.push_str(ident); continue; }
            let mut kprobe = i;
            while kprobe < masked.len() && masked[kprobe].is_ascii_whitespace() { kprobe += 1; }
            let arrow_next = kprobe + 1 < masked.len() && masked[kprobe] == b'-' && masked[kprobe + 1] == b'>';
            let keyword = ["return","if","for","while","switch","case","sizeof","typeof","struct","union","enum","const","volatile","void","int","long","char","short","unsigned","signed","int64_t","break","continue","goto","do","else"].contains(&ident);
            if ctx.aliases.get(ident).is_some() || (arrow_next && !keyword) {
                let pref = ctx.aliases.get(ident).cloned().unwrap_or_else(|| sanitize(ident));
                let mut k = i;
                while k < masked.len() && masked[k].is_ascii_whitespace() { k += 1; }
                if k + 1 < masked.len() && masked[k] == b'-' && masked[k + 1] == b'>' {
                    let mut parts: Vec<String> = Vec::new();
                    let mut p = k;
                    loop {
                        if p + 1 < masked.len() && masked[p] == b'-' && masked[p + 1] == b'>' {
                            p += 2;
                            while p < masked.len() && masked[p].is_ascii_whitespace() { p += 1; }
                            let fst = p;
                            if p < masked.len() && is_ident_start(masked[p]) {
                                p += 1; while p < masked.len() && is_ident_char(masked[p]) { p += 1; }
                                parts.push(sanitize(&code[fst..p]));
                            } else { break; }
                        } else { break; }
                    }
                    if parts.is_empty() { return Err(format!("bad_member_chain:{ident}")); }
                    let field = format!("{}__{}", pref, parts.join("__"));
                    ctx.add_ptr_field(&field);
                    out.push_str(&format!("s.{}", field));
                    i = p;
                    continue;
                } else if ctx.aliases.get(ident).is_some() {
                    ctx.add_field(&pref);
                    out.push_str(&format!("s.{}", pref));
                    continue;
                }
            }
            out.push_str(ident);
            continue;
        }
        out.push(code.as_bytes()[i] as char);
        i += 1;
    }
    Ok(out)
}

fn rewrite_calls(code: &str, ctx: &mut Ctx) -> Result<String, String> {
    let masked = mask_c(code);
    let mut out = String::new();
    let mut i = 0usize;
    while i < masked.len() {
        let b = masked[i];
        if is_ident_start(b) {
            let st = i; i += 1;
            while i < masked.len() && is_ident_char(masked[i]) { i += 1; }
            let ident = &code[st..i];
            let mut k = i;
            while k < masked.len() && masked[k].is_ascii_whitespace() { k += 1; }
            if k < masked.len() && masked[k] == b'(' {
                let end = find_matching(&masked, k, b'(', b')').ok_or_else(|| format!("unmatched_call_paren:{ident}"))?;
                let inside = &code[k + 1..end];
                let args = split_top(inside);
                let ctrl = matches!(ident, "if" | "for" | "while" | "switch" | "return" | "sizeof" | "typeof");
                if ctrl {
                    out.push_str(ident);
                    out.push('(');
                    out.push_str(&rewrite_calls(inside, ctx)?);
                    out.push(')');
                    i = end + 1;
                    continue;
                }
                let log_like = ["dev_err","dev_warn","dev_info","dev_dbg","dev_notice","dev_vdbg","dev_err_probe",
                    "pr_err","pr_warn","pr_info","pr_debug","pr_notice","netdev_err","netdev_warn","netdev_info","netdev_dbg",
                    "WARN_ON","WARN","WARN_ON_ONCE","BUG_ON","BUG","might_sleep","pm_runtime_get_sync","pm_runtime_put",
                    "pm_runtime_put_sync","pm_runtime_disable","pm_runtime_enable"];
                if log_like.contains(&ident) {
                    ctx.add_field("log_seq");
                    ctx.op("log", "log_seq", ident);
                    out.push_str("s.log_seq = s.log_seq + 1");
                    i = end + 1;
                    continue;
                }
                let args_rw: Vec<String> = if ident == "__placeholder_never__" { Vec::new() } else { args.iter().map(|a| rewrite_calls(a, ctx)).collect::<Result<_, _>>()? };
                let lower = ident.to_ascii_lowercase();
                let rep: String;
                if ["readb","readw","readl","readq","ioread8","ioread16","ioread32","ioread64"].contains(&ident) {
                    let n = ctx.mmio_in; ctx.mmio_in += 1;
                    let f = format!("mmio_in_{}", n);
                    ctx.add_field(&f);
                    ctx.op("mmio_read", &f, &format!("{}#{}", ident, n));
                    rep = format!("s.{}", f);
                } else if ["writeb","writew","writel","writeq","iowrite8","iowrite16","iowrite32","iowrite64"].contains(&ident) {
                    if args_rw.len() < 2 { return Err(format!("bad_mmio_write_args:{ident}")); }
                    let n = ctx.mmio_out; ctx.mmio_out += 1;
                    let f = format!("mmio_out_{}", n);
                    ctx.add_field(&f);
                    let af = format!("mmio_addr_{}", n);
                    ctx.add_field(&af);
                    ctx.op("mmio_write", &f, &format!("{}#{} addr_arg={}", ident, n, args.get(1).cloned().unwrap_or_default().chars().take(80).collect::<String>()));
                    rep = format!("s.{} = {}", f, args_rw[0]);
                } else if ["dma_wmb","dma_rmb","dma_mb","wmb","rmb","mb","smp_wmb","smp_rmb","smp_mb","barrier","virt_wmb","virt_rmb","virt_mb"].contains(&ident) {
                    ctx.add_field("barrier_seq");
                    ctx.op("barrier", "barrier_seq", ident);
                    rep = "s.barrier_seq = s.barrier_seq + 1".to_string();
                } else if ["likely","unlikely","READ_ONCE"].contains(&ident) {
                    if args_rw.is_empty() { return Err(format!("bad_macro_args:{ident}")); }
                    rep = format!("({})", args_rw[0]);
                } else if ident == "WRITE_ONCE" {
                    if args_rw.len() < 2 { return Err("bad_WRITE_ONCE".into()); }
                    rep = format!("(({}) = ({}))", args_rw[0], args_rw[1]);
                } else if ["cpu_to_le16","cpu_to_le32","cpu_to_le64","le16_to_cpu","le32_to_cpu","le64_to_cpu",
                            "cpu_to_be16","cpu_to_be32","cpu_to_be64","be16_to_cpu","be32_to_cpu","be64_to_cpu",
                            "lower_32_bits","virtio16_to_cpu","virtio32_to_cpu","virtio64_to_cpu"].contains(&ident) {
                    if args_rw.is_empty() { return Err(format!("bad_macro_args:{ident}")); }
                    let arg = args_rw.last().cloned().unwrap_or_default();
                    if lower.contains("lower_32") { rep = format!("(({}) & 0xffffffff)", arg); }
                    else { rep = format!("({})", arg); }
                } else if ["cpu_to_virtio16","cpu_to_virtio32","cpu_to_virtio64"].contains(&ident) {
                    if args_rw.len() < 2 { return Err(format!("bad_macro_args:{ident}")); }
                    rep = format!("({})", args_rw[1]);
                } else if ident == "upper_32_bits" {
                    if args_rw.is_empty() { return Err("bad_upper_32_bits".into()); }
                    rep = format!("(({}) >> 32)", args_rw[0]);
                } else if ident == "BIT" {
                    if args_rw.is_empty() { return Err("bad_BIT".into()); }
                    rep = format!("(1 << ({}))", args_rw[0]);
                } else if ident == "IS_ERR" {
                    if args_rw.is_empty() { return Err("bad_IS_ERR".into()); }
                    rep = format!("(({}) < 0)", args_rw[0]);
                } else if ["PTR_ERR","ERR_PTR","ERR_CAST"].contains(&ident) {
                    if args_rw.is_empty() { return Err(format!("bad_{ident}")); }
                    rep = format!("({})", args_rw[0]);
                } else if ["dma_map_single","dma_map_page","dma_map_resource","dma_alloc_coherent","dma_alloc_attrs","dma_pool_alloc","dma_map_sg","dma_map_sg_attrs"].contains(&ident) {
                    let n = ctx.dma_next; ctx.dma_next += 1;
                    let live = format!("dma_live_{}", n);
                    ctx.add_field(&live);
                    ctx.op("dma_map", &live, ident);
                    ctx.dma_live.push(n);
                    rep = format!("s.{} = 1", live);
                } else if ["dma_unmap_single","dma_unmap_page","dma_free_coherent","dma_free_attrs","dma_pool_free","dma_unmap_sg","dma_unmap_sg_attrs"].contains(&ident) {
                    let n = if let Some(x) = ctx.dma_live.pop() { x } else {
                        return Err(format!("dma_unmap_without_map:{}", ident));
                    };
                    let live = format!("dma_live_{}", n);
                    ctx.add_field(&live);
                    ctx.op("dma_unmap", &live, ident);
                    rep = format!("s.{} = 0", live);
                } else if ["dev_err","dev_warn","dev_info","dev_dbg","dev_notice","dev_vdbg","dev_err_probe","pr_err","pr_warn","pr_info","pr_debug","pr_notice","netdev_err","netdev_warn","netdev_info","netdev_dbg","WARN_ON","WARN"].contains(&ident) {
                    ctx.add_field("log_seq");
                    ctx.op("log", "log_seq", ident);
                    rep = "s.log_seq = s.log_seq + 1".to_string();
                } else if ["swab32","__swab32","swab16","__swab16","swab64","__swab64"].contains(&ident) {
                    if args_rw.is_empty() { return Err(format!("bad_{ident}")); }
                    rep = format!("({})", args_rw[0]);
                } else if ident == "FIELD_GET" {
                    if args_rw.len() < 2 { return Err("bad_FIELD_GET".into()); }
                    rep = format!("(({}) & ({}) )", args_rw[1], args_rw[0]);
                } else if ident == "FIELD_PREP" {
                    if args_rw.len() < 2 { return Err("bad_FIELD_PREP".into()); }
                    rep = format!("(({}) & ({}) )", args_rw[1], args_rw[0]);
                } else if ident == "GENMASK" || ident == "GENMASK_ULL" {
                    if args_rw.len() < 2 { return Err("bad_GENMASK".into()); }
                    rep = format!("(((1 << (({}) + 1)) - 1) ^ ((1 << ({})) - 1))", args_rw[0], args_rw[1]);
                } else if ident == "BIT_ULL" {
                    if args_rw.is_empty() { return Err("bad_BIT_ULL".into()); }
                    rep = format!("(1 << ({}))", args_rw[0]);
                } else if ident == "container_of" {
                    if args_rw.is_empty() { return Err("bad_container_of".into()); }
                    rep = format!("({})", args_rw[0]);
                } else if ["clamp","clamp_t","roundup","round_down","DIV_ROUND_UP","DIV_ROUND_CLOSEST"].contains(&ident) {
                    if args_rw.len() >= 2 {
                        rep = format!("({})", args_rw[args_rw.len() - 1]);
                    } else {
                        rep = "(0)".to_string();
                    }
                } else {
                    // Mechanical external-call lowering: preserve observable call as a
                    // state event, and model any returned value as a nondeterministic
                    // input-state field. No external helper logic is reimplemented.
                    let mut after = end + 1;
                    while after < masked.len() && masked[after].is_ascii_whitespace() { after += 1; }
                    let next_semi = after < masked.len() && masked[after] == b';';
                    let mut prev = st;
                    while prev > 0 && masked[prev - 1].is_ascii_whitespace() { prev -= 1; }
                    let prev_ch = if prev == 0 { b';' } else { masked[prev - 1] };
                    let stmt_pos = next_semi && matches!(prev_ch, b';' | b'{' | b'}' | b')');
                    if stmt_pos {
                        ctx.add_field("log_seq");
                        ctx.op("external_call", "log_seq", &format!("{} stmt", ident));
                        rep = "s.log_seq = s.log_seq + 1".to_string();
                    } else {
                        let n = ctx.ext_next; ctx.ext_next += 1;
                        let f = format!("ext_ret_{}", n);
                        ctx.add_field(&f);
                        ctx.op("external_call", &f, &format!("{} return", ident));
                        rep = format!("s.{}", f);
                    }
                }
                out.push_str(&rep);
                i = end + 1;
                continue;
            }
            out.push_str(ident);
            continue;
        }
        out.push(code.as_bytes()[i] as char);
        i += 1;
    }
    Ok(out)
}

fn normalize_types(code: &str) -> String {
    // multi-word first
    let mut s = code.to_string();
    for (a, b) in [("unsigned long long", "int64_t"), ("unsigned long", "int64_t"),
                   ("unsigned int", "int64_t"), ("unsigned short", "int64_t"),
                   ("unsigned char", "int64_t"), ("signed long", "int64_t"),
                   ("signed int", "int64_t"), ("long long", "int64_t")] {
        while s.contains(a) { s = s.replace(a, b); }
    }
    let map: BTreeMap<&str, &str> = [
        ("u8","int64_t"),("u16","int64_t"),("u32","int64_t"),("u64","int64_t"),
        ("s8","int64_t"),("s16","int64_t"),("s32","int64_t"),("s64","int64_t"),
        ("__u8","int64_t"),("__u16","int64_t"),("__u32","int64_t"),("__u64","int64_t"),
        ("__s8","int64_t"),("__s16","int64_t"),("__s32","int64_t"),("__s64","int64_t"),
        ("__le16","int64_t"),("__le32","int64_t"),("__le64","int64_t"),
        ("__be16","int64_t"),("__be32","int64_t"),("__be64","int64_t"),
        ("uint8_t","int64_t"),("uint16_t","int64_t"),("uint32_t","int64_t"),("uint64_t","int64_t"),
        ("int8_t","int64_t"),("int16_t","int64_t"),("int32_t","int64_t"),("int64_t","int64_t"),
        ("uint","int64_t"),("ulong","int64_t"),("size_t","int64_t"),("ssize_t","int64_t"),
        ("dma_addr_t","int64_t"),("phys_addr_t","int64_t"),("resource_size_t","int64_t"),
        ("ktime_t","int64_t"),("gfp_t","int64_t"),("loff_t","int64_t"),("irqreturn_t","int64_t"),
        ("bool","int64_t"),("_Bool","int64_t"),("unsigned","int64_t"),("signed","int64_t"),
        ("int","int64_t"),("long","int64_t"),("short","int64_t"),("char","int64_t"),
        ("const",""),("volatile",""),("static",""),("inline",""),
        ("NULL","0"),("true","1"),("false","0"),("__user",""),("__iomem",""),("__force",""),
    ].iter().cloned().collect();
    let b = mask_c(&s);
    let bytes = s.as_bytes().to_vec();
    let mut out = String::new();
    let mut i = 0usize;
    while i < b.len() {
        if is_ident_start(b[i]) {
            let st = i; i += 1;
            while i < b.len() && is_ident_char(b[i]) { i += 1; }
            let tok = &s[st..i];
            if let Some(rep) = map.get(tok) { out.push_str(rep); }
            else { out.push_str(tok); }
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}


#[derive(Clone)]
enum Stmt {
    Block(Vec<Stmt>),
    If { cond: String, then_s: Box<Stmt>, else_s: Option<Box<Stmt>> },
    Simple(String),
    Raw(String),
}

struct StmtParser<'a> {
    src: &'a str,
    m: Vec<u8>,
    pos: usize,
}

impl<'a> StmtParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.m.len() && self.m[self.pos].is_ascii_whitespace() { self.pos += 1; }
    }
    fn starts_word(&self, w: &str) -> bool {
        let b = w.as_bytes();
        if self.pos + b.len() > self.m.len() { return false; }
        if &self.m[self.pos..self.pos+b.len()] != b { return false; }
        if self.pos + b.len() < self.m.len() && is_ident_char(self.m[self.pos+b.len()]) { return false; }
        true
    }
    fn parse(&mut self) -> Result<Stmt,String> {
        self.skip_ws();
        if self.pos >= self.m.len() { return Err("unexpected_eof_in_cfg".into()); }
        if self.m[self.pos] == b'{' {
            self.pos += 1;
            let mut v = Vec::new();
            loop {
                self.skip_ws();
                if self.pos >= self.m.len() { return Err("unclosed_block_in_cfg".into()); }
                if self.m[self.pos] == b'}' { self.pos += 1; break; }
                v.push(self.parse()?);
            }
            return Ok(Stmt::Block(v));
        }
        if self.starts_word("if") {
            self.pos += 2; self.skip_ws();
            if self.pos >= self.m.len() || self.m[self.pos] != b'(' { return Err("malformed_if_in_cfg".into()); }
            let lp = self.pos;
            let rp = find_matching(&self.m, lp, b'(', b')').ok_or("unmatched_if_paren")?;
            let cond = self.src[lp+1..rp].trim().to_string();
            self.pos = rp + 1;
            let then_s = Box::new(self.parse()?);
            self.skip_ws();
            let mut else_s = None;
            if self.starts_word("else") {
                self.pos += 4;
                else_s = Some(Box::new(self.parse()?));
            }
            return Ok(Stmt::If { cond, then_s, else_s });
        }
        if self.starts_word("for") || self.starts_word("while") {
            let start = self.pos;
            let kwlen = if self.starts_word("for") { 3 } else { 5 };
            self.pos += kwlen; self.skip_ws();
            if self.pos >= self.m.len() || self.m[self.pos] != b'(' { return Err("malformed_loop_in_cfg".into()); }
            let rp = find_matching(&self.m, self.pos, b'(', b')').ok_or("unmatched_loop_paren")?;
            self.pos = rp + 1;
            let _body = self.parse()?;
            return Ok(Stmt::Raw(self.src[start..self.pos].to_string()));
        }
        let start = self.pos;
        if self.m[self.pos] == b'}' { return Err("unexpected_rbrace_in_cfg".into()); }
        let mut par = 0i32;
        while self.pos < self.m.len() {
            let c = self.m[self.pos];
            if c == b'(' { par += 1; }
            if c == b')' { par -= 1; }
            if c == b';' && par <= 0 { self.pos += 1; break; }
            if c == b'}' && par <= 0 { break; }
            self.pos += 1;
        }
        if self.pos == start { return Err("cfg_parser_no_progress".into()); }
        let text = self.src[start..self.pos].trim().to_string();
        Ok(Stmt::Simple(text))
    }
}

fn has_return_word(s: &str) -> bool {
    let m = mask_c(s);
    let mut i = 0usize;
    while i + 6 <= m.len() {
        if &m[i..i+6] == b"return"
            && (i == 0 || !is_ident_char(m[i-1]))
            && (i + 6 == m.len() || !is_ident_char(m[i+6])) { return true; }
        i += 1;
    }
    false
}

fn stmt_has_return(st: &Stmt) -> bool {
    match st {
        Stmt::Block(v) => v.iter().any(stmt_has_return),
        Stmt::If { then_s, else_s, .. } => stmt_has_return(then_s) || else_s.as_ref().map(|e| stmt_has_return(e)).unwrap_or(false),
        Stmt::Simple(t) => has_return_word(t),
        Stmt::Raw(t) => has_return_word(t),
    }
}

fn compile_stmt_cfg(st: &Stmt, cont: &str) -> Result<String,String> {
    match st {
        Stmt::Block(v) => {
            if !stmt_has_return(st) {
                let code = compile_list_cfg(v, "")?;
                Ok(if cont.trim().is_empty() { code } else { format!("{} {}", code, cont) })
            } else {
                compile_list_cfg(v, cont)
            }
        }
        Stmt::If { cond, then_s, else_s } => {
            if !stmt_has_return(st) {
                let mut then_c = compile_stmt_cfg(then_s, "")?;
                let mut else_c = match else_s { Some(e) => compile_stmt_cfg(e, "")?, None => String::new() };
                if then_c.trim().is_empty() { then_c = "s.ret = s.ret;".to_string(); }
                if else_c.trim().is_empty() { else_c = "s.ret = s.ret;".to_string(); }
                let ifs = format!("if ({}) {{ {} }} else {{ {} }}", cond, then_c, else_c);
                return Ok(if cont.trim().is_empty() { ifs } else { format!("{} {}", ifs, cont) });
            }
            let mut then_c = compile_stmt_cfg(then_s, cont)?;
            let mut else_c = match else_s {
                Some(e) => compile_stmt_cfg(e, cont)?,
                None => cont.to_string(),
            };
            if then_c.trim().is_empty() { then_c = "s.ret = s.ret;".to_string(); }
            if else_c.trim().is_empty() { else_c = "s.ret = s.ret;".to_string(); }
            Ok(format!("if ({}) {{ {} }} else {{ {} }}", cond, then_c, else_c))
        }
        Stmt::Simple(t) => {
            let trim = t.trim();
            if let Some(rest) = trim.strip_prefix("return") {
                if rest.is_empty() || !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
                    let expr = rest.trim().trim_end_matches(';').trim();
                    let ret = if expr.is_empty() { "s.ret = 0;".to_string() } else { format!("s.ret = {};", expr) };
                    return Ok(ret);
                }
            }
            if trim.is_empty() { return Ok(cont.to_string()); }
            Ok(format!("{} {}", trim, cont))
        }
        Stmt::Raw(t) => {
            if has_return_word(t) { return Err("return_inside_loop_requires_cfg_desugar".into()); }
            if cont.trim().is_empty() { Ok(t.clone()) } else { Ok(format!("{} {}", t, cont)) }
        }
    }
}

fn compile_list_cfg(stmts: &[Stmt], tail: &str) -> Result<String,String> {
    let mut cur = tail.to_string();
    for st in stmts.iter().rev() {
        cur = compile_stmt_cfg(st, &cur)?;
    }
    Ok(cur)
}

fn lower_returns_cfg(body: &str) -> Result<String,String> {
    let m = mask_c(body);
    let mut p = StmtParser { src: body, m, pos: 0 };
    let mut stmts = Vec::new();
    loop {
        p.skip_ws();
        if p.pos >= p.m.len() { break; }
        let before = p.pos;
        let st = p.parse()?;
        if p.pos <= before { return Err("cfg_parser_no_progress".into()); }
        stmts.push(st);
    }
    let out = compile_list_cfg(&stmts, "")?;
    if out.len() > 120000 { return Err("cfg_lowering_too_large".into()); }
    Ok(out)
}


fn simplify_casts_and_complements(s: &str) -> String {
    let mut out = s.to_string();
    for pat in ["~(int64_t)0", "~((int64_t)0)", "~(int64_t) 0"] {
        out = out.replace(pat, "(-1)");
    }
    out = out.replace("(int64_t) ", "").replace("(int64_t)", "");
    out = out.replace("~0", "(-1)");
    out
}

fn transform_returns(body: &str, ctx: &mut Ctx) -> Result<String, String> {
    let masked = mask_c(body);
    let mut out = String::new();
    let mut i = 0usize;
    while i < masked.len() {
        if is_ident_start(masked[i]) {
            let st = i; i += 1;
            while i < masked.len() && is_ident_char(masked[i]) { i += 1; }
            let ident = &body[st..i];
            if ident == "return" {
                let mut j = i;
                while j < masked.len() && masked[j] != b';' { j += 1; }
                if j >= masked.len() { return Err("return_without_semicolon".into()); }
                let expr = body[i..j].trim();
                ctx.add_field("ret");
                if expr.is_empty() { out.push_str("s.ret = 0;"); }
                else { out.push_str(&format!("s.ret = {};", expr)); }
                i = j + 1;
                continue;
            }
            out.push_str(ident);
            continue;
        }
        out.push(body.as_bytes()[i] as char);
        i += 1;
    }
    Ok(out)
}

fn add_statement_tokens(body: &str, ctx: &Ctx) -> String {
    let masked = mask_c(body);
    let mut out = String::new();
    let mut last = 0usize;
    let mut paren = 0i32;
    let mut i = 0usize;
    while i < masked.len() {
        let c = masked[i];
        if c == b'(' { paren += 1; }
        if c == b')' { paren -= 1; }
        if paren == 0 && c == b';' {
            let chunk = &body[last..=i];
            out.push_str(chunk);
            let trimmed = chunk.trim_start();
            if chunk.contains("s.mmio_out_") && chunk.contains('=') && !chunk.contains("==") {
                out.push_str(" s.doorbell_seq = s.doorbell_seq + 1;");
            }
            let mut is_ptr_store = false;
            for f in &ctx.ptr_fields {
                let pat = format!("s.{}", f);
                if chunk.contains(&pat) && chunk.contains('=') && !chunk.contains(&format!("{} ==", pat)) {
                    // exclude declarations like `int64_t s...` impossible; and comparisons handled
                    let pos = chunk.find(&pat).unwrap_or(0);
                    let after = chunk[pos + pat.len()..].trim_start();
                    if after.starts_with('=') && !after.starts_with("==") { is_ptr_store = true; }
                }
            }
            if is_ptr_store && trimmed != "" { out.push_str(" s.desc_seq = s.desc_seq + 1;"); }
            last = i + 1;
        }
        i += 1;
    }
    if last < body.len() { out.push_str(&body[last..]); }
    out
}

fn collect_upper_consts(code: &str, ctx: &Ctx, sig: &SliceSig) -> Vec<String> {
    let masked = mask_c(code);
    let mut vars: BTreeSet<String> = BTreeSet::new();
    for p in &sig.params { vars.insert(p.name.clone()); }
    vars.insert("s".into()); vars.insert("if".into()); vars.insert("for".into());
    vars.insert("while".into()); vars.insert("return".into()); vars.insert("else".into());
    vars.insert("int64_t".into()); vars.insert("break".into()); vars.insert("continue".into());
    let b = masked;
    let mut i = 0usize;
    let mut consts = BTreeSet::new();
    while i < b.len() {
        if is_ident_start(b[i]) {
            let st = i; i += 1;
            while i < b.len() && is_ident_char(b[i]) { i += 1; }
            let tok = &code[st..i];
            // skip members after '.'
            let mut k = st;
            while k > 0 && (code.as_bytes()[k-1] as char).is_ascii_whitespace() { k -= 1; }
            if k > 0 && code.as_bytes()[k-1] == b'.' { continue; }
            if vars.contains(tok) { continue; }
            let all_upper = tok.chars().all(|c| !c.is_ascii_lowercase());
            if all_upper && tok.chars().any(|c| c.is_ascii_uppercase()) {
                consts.insert(tok.to_string());
            }
        } else { i += 1; }
    }
    consts.into_iter().collect()
}

fn suggest_properties(ctx: &Ctx, raw_body: &str) -> Vec<String> {
    let mut props = Vec::new();
    let has_mmio_write = ctx.ops.iter().any(|o| o.kind == "mmio_write");
    let has_barrier = ctx.ops.iter().any(|o| o.kind == "barrier");
    let has_mmio_read = ctx.ops.iter().any(|o| o.kind == "mmio_read");
    let has_dma = ctx.ops.iter().any(|o| o.kind.starts_with("dma_"));
    let has_store = ctx.ops.iter().any(|o| o.kind == "field_store") || !ctx.ptr_fields.is_empty();
    let has_index_math = raw_body.contains('%') || raw_body.contains("&") || raw_body.contains(">>") || raw_body.contains("<<") || raw_body.contains("len") || raw_body.contains("size") || raw_body.contains("index") || raw_body.contains("offset");
    let is_irq = ctx.ops.iter().any(|o| o.kind == "irq") || raw_body.contains("IRQ_") || raw_body.contains("irq") || raw_body.contains("status");
    if has_mmio_write || has_barrier || has_store { props.push("weak_memory".into()); }
    if has_index_math || has_mmio_read { props.push("bounds".into()); }
    if has_dma { props.push("dma_ownership".into()); }
    if is_irq { props.push("irq_mask".into()); }
    if raw_body.contains("goto ") || raw_body.contains("err") { props.push("error_rollback".into()); }
    props
}


fn replace_state_reads(code: &str, ctx: &Ctx) -> String {
    let masked = mask_c(code);
    let mut out = String::new();
    let mut i = 0usize;
    while i < masked.len() {
        if masked[i] == b's' && i + 1 < masked.len() && masked[i + 1] == b'.' {
            let mut j = i + 2;
            while j < masked.len() && is_ident_char(masked[j]) { j += 1; }
            let field = &code[i + 2..j];
            if ctx.field_set.contains(field) {
                out.push_str(&format!("in_{}", field));
                i = j;
                continue;
            }
        }
        out.push(code.as_bytes()[i] as char);
        i += 1;
    }
    out
}


fn rewrite_mapped_reads(code: &str, map: &BTreeMap<String, String>) -> String {
    let masked = mask_c(code);
    let mut out = String::new();
    let mut i = 0usize;
    while i < masked.len() {
        if is_ident_start(masked[i]) {
            let st = i; i += 1;
            while i < masked.len() && is_ident_char(masked[i]) { i += 1; }
            let tok = &code[st..i];
            if let Some(rep) = map.get(tok) { out.push_str(rep); }
            else { out.push_str(tok); }
        } else { out.push(code.as_bytes()[i] as char); i += 1; }
    }
    out
}

fn ssa_locals(code: &str, ctx: &Ctx) -> Result<String, String> {
    let masked = mask_c(code);
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut next_id = 0usize;
    let mut newvar = |name: &str, counts: &mut BTreeMap<String, usize>, next_id: &mut usize| -> String {
        let c = counts.entry(name.to_string()).or_insert(0);
        let id = *c; *c += 1;
        let v = format!("lv_{}_v{}_{}", sanitize(name), id, *next_id);
        *next_id += 1;
        v
    };
    let mut out = String::new();
    let mut last = 0usize;
    let mut paren = 0i32;
    let mut i = 0usize;
    while i < masked.len() {
        let c = masked[i];
        if c == b'(' { paren += 1; }
        if c == b')' { paren -= 1; }
        if paren == 0 && (c == b';' || c == b'{' || c == b'}') {
            let has_semi = c == b';';
            let chunk = &code[last..i];
            let term = c as char;
            let trim = chunk.trim();
            let mut handled = false;
            if has_semi {
                if let Some(rest) = trim.strip_prefix("int64_t ") {
                    if !rest.contains("(*") {
                        let decls = split_top(rest.trim_end_matches(';'));
                        let mut stmts = String::new();
                        let mut ok_decl = true;
                        for d in decls {
                            let d = d.trim();
                            if d.is_empty() { continue; }
                            if d.contains('[') || d.contains('*') || d.contains("struct ") { ok_decl = false; break; }
                            let (lhs, init) = if let Some(eq) = d.find('=') {
                                (d[..eq].trim(), d[eq + 1..].trim())
                            } else { (d, "0") };
                            let name: String = lhs.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                            if name.is_empty() || name != lhs {
                                ok_decl = false; break;
                            }
                            if ctx.field_set.contains(&name) {
                                ok_decl = false; break;
                            }
                            let init_rw = rewrite_mapped_reads(init, &map);
                            let v = newvar(&name, &mut counts, &mut next_id);
                            stmts.push_str(&format!("int64_t {} = {}; ", v, init_rw));
                            map.insert(name, v);
                        }
                        if ok_decl && !stmts.is_empty() {
                            out.push_str(&stmts);
                            handled = true;
                        }
                    }
                }
                if !handled && !trim.is_empty() && trim.starts_with('(') {
                    let t = trim.trim_end_matches(';').trim();
                    let tb = t.as_bytes();
                    let mut k = 0usize;
                    while k < tb.len() && tb[k] == b'(' { k += 1; }
                    let id_start = k;
                    if k < tb.len() && is_ident_start(tb[k]) {
                        k += 1; while k < tb.len() && is_ident_char(tb[k]) { k += 1; }
                        let name = &t[id_start..k];
                        if let Some(_oldv) = map.get(name).cloned() {
                            while k < tb.len() && (tb[k] == b')' || tb[k].is_ascii_whitespace()) { k += 1; }
                            if k < tb.len() && tb[k] == b'=' && !(k + 1 < tb.len() && tb[k+1] == b'=') {
                                let mut rhs = t[k+1..].trim().to_string();
                                if rhs.ends_with(')') { rhs.pop(); }
                                let rhs = rhs.trim().to_string();
                                let rhs_rw = rewrite_mapped_reads(&rhs, &map);
                                let v = newvar(name, &mut counts, &mut next_id);
                                out.push_str(&format!("int64_t {} = ({}); ", v, rhs_rw));
                                map.insert(name.to_string(), v);
                                handled = true;
                            }
                        }
                    }
                }
                if !handled && !trim.is_empty() && !trim.starts_with("if") && !trim.starts_with("for")
                    && !trim.starts_with("while") && !trim.starts_with("return") && !trim.starts_with("switch")
                    && !trim.starts_with("s.") && !trim.starts_with("int64_t") {
                    // local variable assignment name op= expr;
                    let tb = trim.as_bytes();
                    let mut k = 0usize;
                    if k < tb.len() && is_ident_start(tb[k]) {
                        k += 1; while k < tb.len() && is_ident_char(tb[k]) { k += 1; }
                        let name = &trim[..k];
                        if let Some(oldv) = map.get(name).cloned() {
                            let rem = trim[k..].trim_start();
                            let ops = ["<<=", ">>=", "+=", "-=", "*=", "/=", "%=", "|=", "&=", "^=", "="];
                            let mut matched = None;
                            for op in ops {
                                if rem.starts_with(op) {
                                    if op == "=" && rem.starts_with("==") { continue; }
                                    matched = Some((op, rem[op.len()..].trim()));
                                    break;
                                }
                            }
                            if let Some((op, rhs)) = matched {
                                let rhs_rw = rewrite_mapped_reads(rhs, &map);
                                let newexpr = match op {
                                    "=" => format!("({})", rhs_rw),
                                    "+=" => format!("(({}) + ({}))", oldv, rhs_rw),
                                    "-=" => format!("(({}) - ({}))", oldv, rhs_rw),
                                    "*=" => format!("(({}) * ({}))", oldv, rhs_rw),
                                    "/=" => format!("(({}) / ({}))", oldv, rhs_rw),
                                    "%=" => format!("(({}) % ({}))", oldv, rhs_rw),
                                    "|=" => format!("(({}) | ({}))", oldv, rhs_rw),
                                    "&=" => format!("(({}) & ({}))", oldv, rhs_rw),
                                    "^=" => format!("(({}) ^ ({}))", oldv, rhs_rw),
                                    "<<=" => format!("(({}) << ({}))", oldv, rhs_rw),
                                    ">>=" => format!("(({}) >> ({}))", oldv, rhs_rw),
                                    _ => format!("({})", rhs_rw),
                                };
                                let v = newvar(name, &mut counts, &mut next_id);
                                out.push_str(&format!("int64_t {} = {}; ", v, newexpr));
                                map.insert(name.to_string(), v);
                                handled = true;
                            }
                        }
                    }
                }
            }
            if !handled {
                let rw = rewrite_mapped_reads(chunk, &map);
                out.push_str(&rw);
                out.push(term);
            } else if !has_semi {
                out.push(term);
            }
            last = i + 1;
        }
        i += 1;
    }
    if last < code.len() {
        out.push_str(&rewrite_mapped_reads(&code[last..], &map));
    }
    if out.contains("int64_t") {
        // no-op: declarations are allowed
    }
    Ok(out)
}

fn make_reversible_body(code: &str, ctx: &Ctx) -> Result<String, String> {
    let masked = mask_c(code);
    let mut out = String::new();
    let mut i = 0usize;
    while i < masked.len() {
        if masked[i] == b's' && i + 1 < masked.len() && masked[i + 1] == b'.' {
            let mut j = i + 2;
            while j < masked.len() && is_ident_char(masked[j]) { j += 1; }
            let field = code[i + 2..j].to_string();
            if !ctx.field_set.contains(&field) {
                out.push_str(&code[i..j]);
                i = j;
                continue;
            }
            let mut k = j;
            while k < masked.len() && masked[k].is_ascii_whitespace() { k += 1; }
            let ops = ["<<=", ">>=", "+=", "-=", "*=", "/=", "%=", "|=", "&=", "^=", "="];
            let mut found: Option<(&str, usize)> = None;
            for op in ops {
                if code[k..].starts_with(op) {
                    if op == "=" && k + 1 < masked.len() && masked[k + 1] == b'=' { continue; }
                    found = Some((op, k + op.len()));
                    break;
                }
            }
            if let Some((op, astart)) = found {
                // find terminating semicolon of this statement
                let mut semi = astart;
                let mut par = 0i32;
                while semi < masked.len() {
                    let c = masked[semi];
                    if c == b'(' || c == b'[' { par += 1; }
                    if c == b')' || c == b']' { par -= 1; }
                    if c == b';' && par == 0 { break; }
                    semi += 1;
                }
                if semi >= masked.len() { return Err(format!("assignment_without_semicolon field={} at={}", field, i)); }
                let rhs = code[astart..semi].trim();
                if rhs.contains("s.") {
                    // nested state read replaced below
                }
                let rhs_r = replace_state_reads(rhs, ctx);
                let iname = format!("in_{}", field);
                let desired = match op {
                    "=" => format!("({})", rhs_r),
                    "+=" => format!("(({}) + ({}))", iname, rhs_r),
                    "-=" => format!("(({}) - ({}))", iname, rhs_r),
                    "*=" => format!("(({}) * ({}))", iname, rhs_r),
                    "/=" => format!("(({}) / ({}))", iname, rhs_r),
                    "%=" => format!("(({}) % ({}))", iname, rhs_r),
                    "|=" => format!("(({}) | ({}))", iname, rhs_r),
                    "&=" => format!("(({}) & ({}))", iname, rhs_r),
                    "^=" => format!("(({}) ^ ({}))", iname, rhs_r),
                    "<<=" => format!("(({}) << ({}))", iname, rhs_r),
                    ">>=" => format!("(({}) >> ({}))", iname, rhs_r),
                    _ => return Err("unsupported_assignment_op".into()),
                };
                out.push_str(&format!("s.{} ^= (({}) ^ {});", field, desired, iname));
                i = semi + 1;
                continue;
            } else {
                let iname = format!("in_{}", field);
                out.push_str(&iname);
                i = j;
                continue;
            }
        }
        out.push(code.as_bytes()[i] as char);
        i += 1;
    }
    // no direct state field reads should remain in RHS/conditions; assignments are handled
    if out.contains("s.") {
        // allow only LHS `s.<field> ^=`
        let m = mask_c(&out);
        let mut p = 0usize;
        while p < m.len() {
            if m[p] == b's' && p + 1 < m.len() && m[p+1] == b'.' {
                let mut q = p + 2; while q < m.len() && is_ident_char(m[q]) { q += 1; }
                let mut r = q; while r < m.len() && m[r].is_ascii_whitespace() { r += 1; }
                if !out[r..].starts_with("^=") {
                    return Err(format!("non_reversible_state_read_remaining:s.{}", &out[p+2..q]));
                }
                p = q;
            } else { p += 1; }
        }
    }
    Ok(out)
}

fn desugar_switch_simple(body: &str) -> Option<String> {
    let mut cur = body.to_string();
    for _ in 0..16 {
        let masked = mask_c(&cur);
        let bytes = masked.as_slice();
        let mut pos = None;
        let mut i = 0usize;
        while i + 6 <= bytes.len() {
            if &bytes[i..i + 6] == b"switch" && (i == 0 || !is_ident_char(bytes[i - 1]))
                && (i + 6 == bytes.len() || !is_ident_char(bytes[i + 6])) {
                pos = Some(i); break;
            }
            i += 1;
        }
        let Some(sp) = pos else { return Some(cur); };
        let mut p = sp + 6;
        while p < bytes.len() && bytes[p].is_ascii_whitespace() { p += 1; }
        if p >= bytes.len() || bytes[p] != b'(' { return None; }
        let rp = find_matching(bytes, p, b'(', b')')?;
        let cond = cur[p + 1..rp].trim().to_string();
        let mut b = rp + 1;
        while b < bytes.len() && bytes[b].is_ascii_whitespace() { b += 1; }
        if b >= bytes.len() || bytes[b] != b'{' { return None; }
        let be = find_matching(bytes, b, b'{', b'}')?;
        let block = &cur[b + 1..be];
        let bm = mask_c(block);
        let bb = bm.as_slice();
        let mut labels: Vec<(Option<String>, usize, usize)> = Vec::new();
        let mut par = 0i32; let mut br = 0i32; let mut sq = 0i32;
        let mut j = 0usize;
        while j < bb.len() {
            let c = bb[j];
            if c == b'(' { par += 1; }
            if c == b')' { par -= 1; }
            if c == b'{' { br += 1; }
            if c == b'}' { br -= 1; }
            if c == b'[' { sq += 1; }
            if c == b']' { sq -= 1; }
            if par == 0 && br == 0 && sq == 0 && is_ident_start(c) {
                let st = j; j += 1;
                while j < bb.len() && is_ident_char(bb[j]) { j += 1; }
                let w = &block[st..j];
                if w == "case" || w == "default" {
                    let mut k = j;
                    while k < bb.len() && bb[k] != b':' { k += 1; }
                    if k >= bb.len() { return None; }
                    let expr = if w == "case" { Some(block[j..k].trim().to_string()) } else { None };
                    if !labels.is_empty() {
                        let li = labels.len() - 1;
                        let end = st;
                        labels[li].2 = end;
                    }
                    labels.push((expr, k + 1, block.len()));
                    j = k + 1;
                    continue;
                }
                continue;
            }
            j += 1;
        }
        if labels.is_empty() { return None; }
        let n = labels.len();
        let mut bodies: Vec<String> = Vec::new();
        for idx in 0..n {
            let (_, s, e) = &labels[idx];
            let ch = block[*s..*e].trim().to_string();
            if ch.contains("switch") || ch.contains("for ") || ch.contains("while ") { return None; }
            bodies.push(ch);
        }
        let mut resolved = vec![String::new(); n];
        let mut carry = String::new();
        for idx in (0..n).rev() {
            let mut ch = bodies[idx].replace("break;", " ");
            if !bodies[idx].contains("break;") {
                ch = format!("{} {}", ch, carry);
            }
            resolved[idx] = ch.trim().to_string();
            carry = resolved[idx].clone();
        }
        let mut acc = String::new();
        for idx in (0..n).rev() {
            let (expr, _, _) = &labels[idx];
            let body_txt = if resolved[idx].is_empty() { "s.ret = s.ret;".to_string() } else { resolved[idx].clone() };
            match expr {
                Some(ex) => {
                    let cond_txt = format!("(({}) == ({}))", cond, ex);
                    if acc.trim().is_empty() {
                        acc = format!("if ({}) {{ {} }}", cond_txt, body_txt);
                    } else {
                        acc = format!("if ({}) {{ {} }} else {{ {} }}", cond_txt, body_txt, acc);
                    }
                }
                None => {
                    acc = if acc.trim().is_empty() { body_txt } else { format!("{} {}", body_txt, acc) };
                }
            }
        }
        let mut next = String::new();
        next.push_str(&cur[..sp]);
        next.push_str(&acc);
        next.push_str(&cur[be + 1..]);
        cur = next;
    }
    None
}

fn generate_preport(sig: &SliceSig, body: &str) -> Result<(String, Ctx), String> {
    let mut ctx = Ctx::default();
    for f in ["barrier_seq", "doorbell_seq", "desc_seq", "log_seq", "ret"] { ctx.add_field(f); }
    for p in &sig.params {
        if p.is_ptr { ctx.aliases.insert(p.name.clone(), p.prefix.clone()); }
    }
    // Reject constructs we cannot mechanically lower safely.
    let mut stripped = {
        let mut s = body.to_string();
        s = s.replace("__attribute__", " __attribute__");
        s
    };
    if stripped.contains("goto ") { return Err("goto_forward_desugar_unsupported".into()); }
    if stripped.contains("switch ") || stripped.contains("switch(") {
        stripped = desugar_switch_simple(&stripped).ok_or("switch_desugar_unsupported")?;
    }
    if stripped.contains("switch ") || stripped.contains("switch(") { return Err("switch_desugar_unsupported".into()); }
    if stripped.contains("__asm__") || stripped.contains("asm volatile") || stripped.contains("asm(") { return Err("inline_asm".into()); }
    if stripped.contains("rcu_read_lock") || stripped.contains("rcu_dereference") { return Err("rcu_critical_section".into()); }
    if stripped.contains("while ") || stripped.contains("while(") { return Err("unbounded_while_loop".into()); }
    if stripped.contains("do {") || stripped.contains("do{") { return Err("do_while_loop".into()); }
    let local_removed = remove_pointer_locals(&stripped, &mut ctx)?;
    let chains = replace_member_chains(&local_removed, &mut ctx)?;
    if chains.contains("->") { return Err("unresolved_arrow_member_access".into()); }
    let calls = rewrite_calls(&chains, &mut ctx)?;
    // record real field stores from transformed text before adding tokens
    let masked_calls = mask_c(&calls);
    // actual field store ops in textual order
    {
        let b = masked_calls;
        let mut i = 0usize;
        let mut tmp_ops: Vec<Op> = Vec::new();
        for o in &ctx.ops {
            if o.kind == "mmio_read" || o.kind == "mmio_write" || o.kind == "barrier" || o.kind.starts_with("dma_") || o.kind == "log" {
                tmp_ops.push(o.clone());
            }
        }
        // detect `s.<ptrfield> =` occurrences
        while i < b.len() {
            if b[i] == b's' && i + 1 < b.len() && b[i+1] == b'.' {
                let mut j = i + 2;
                while j < b.len() && is_ident_char(b[j]) { j += 1; }
                let field = &calls[i+2..j];
                let mut k = j;
                while k < b.len() && b[k].is_ascii_whitespace() { k += 1; }
                if k < b.len() && b[k] == b'=' && !(k + 1 < b.len() && b[k+1] == b'=') {
                    if ctx.ptr_fields.contains(field) {
                        tmp_ops.push(Op { kind: "field_store".into(), field: field.to_string(), detail: format!("s.{} =", field) });
                    }
                }
                i = j;
            } else { i += 1; }
        }
        // preserve original op order approximately by source line positions: sort? keep calls order then stores
        if ctx.ptr_fields.is_empty() {
            ctx.ops = tmp_ops.into_iter().filter(|o| o.kind == "field_store" || ctx.ops.iter().any(|x| x.kind == o.kind && x.field == o.field)).collect();
        } else {
            let mut combined = tmp_ops;
            for o in &ctx.ops {
                if !combined.iter().any(|x| x.kind == o.kind && x.field == o.field) {
                    combined.push(o.clone());
                }
            }
            // Keep actual textual order as best as possible: mmio then stores grouped is not exact;
            // store order is represented in ops_order metadata. Use call scan order first.
            if ctx.ops.iter().all(|o| o.kind == "mmio_read" || o.kind == "mmio_write" || o.kind == "barrier" || o.kind.starts_with("dma_") || o.kind == "log") {
                // recompute ops from transformed body in statement order
                let mut ordered = Vec::new();
                let lines: Vec<&str> = calls.lines().collect();
                for line in lines {
                    for o in &ctx.ops {
                        if line.contains(&format!("s.{}", o.field)) && !ordered.iter().any(|x: &Op| x.kind == o.kind && x.field == o.field) {
                            ordered.push(o.clone());
                        }
                    }
                }
                for o in &ctx.ops { if !ordered.iter().any(|x| x.kind == o.kind && x.field == o.field) { ordered.push(o.clone()); } }
                ctx.ops = ordered;
            } else { ctx.ops = combined; }
        }
    }
    let with_tokens = add_statement_tokens(&calls, &ctx);
    let simple = simplify_casts_and_complements(&with_tokens);
    let rets = lower_returns_cfg(&simple)?;
    let mut normalized = normalize_types(&rets);
    normalized = normalized.replace("__attribute__", "").replace("__maybe_unused", "");
    // Reject remaining raw arrows or address-of state field
    if normalized.contains("->") { return Err("residual_arrow_after_lowering".into()); }
    if normalized.contains("&s.") { return Err("address_of_state_field_unsupported".into()); }
    // Strip simple pointer casts like `(int64_t *)` if any remain -> block.
    if normalized.contains("int64_t *") || normalized.contains("void *") { return Err("residual_pointer_type_after_lowering".into()); }
    // Unknown lowercase calls left? rewrite_calls already rejected all calls except keywords/types; check for function-like call leftovers.
    let masked_n = mask_c(&normalized);
    let keywords = ["if","for","while","return","sizeof"];
    let mut j = 0usize;
    while j < masked_n.len() {
        if is_ident_start(masked_n[j]) {
            let st = j; j += 1;
            while j < masked_n.len() && is_ident_char(masked_n[j]) { j += 1; }
            let id = &normalized[st..j];
            let mut k = j; while k < masked_n.len() && masked_n[k].is_ascii_whitespace() { k += 1; }
            if k < masked_n.len() && masked_n[k] == b'(' && !keywords.contains(&id) {
                return Err(format!("residual_call_after_lowering:{}", id));
            }
        } else { j += 1; }
    }
    let consts = collect_upper_consts(&normalized, &ctx, sig);
    let mut pre = String::new();
    pre.push_str("#include <stdint.h>\n");
    for c in &consts { pre.push_str(&format!("#define {} 0\n", c)); }
    pre.push_str("typedef struct {\n");
    for f in &ctx.fields { pre.push_str(&format!("  int64_t {};\n", f)); }
    pre.push_str(&format!("}} St_{};\n", sig.name));
    pre.push_str(&format!("St_{} {}(St_{} s", sig.name, sig.name, sig.name));
    for f in &ctx.fields { pre.push_str(&format!(", int64_t in_{}", f)); }
    for p in &sig.params {
        if !p.is_ptr { pre.push_str(&format!(", int64_t {}", p.name)); }
    }
    pre.push_str(") {\n");
    let init = "s.barrier_seq = 0; s.doorbell_seq = 0; s.desc_seq = 0; s.log_seq = 0; s.ret = 0;\n";
    let init_rev = make_reversible_body(init, &ctx)?;
    let normalized_ssa = ssa_locals(&normalized, &ctx)?;
    let body_rev = make_reversible_body(&normalized_ssa, &ctx)?;
    pre.push_str("  ");
    pre.push_str(&init_rev);
    pre.push_str("\n");
    pre.push_str(&body_rev);
    pre.push_str("\n  return s;\n}\n");
    Ok((pre, ctx))
}

fn make_oracle(dir: &Path, sig: &SliceSig, ctx: &Ctx) -> Result<PathBuf, String> {
    let nfields = ctx.fields.len();
    let scalar_params: Vec<&Param> = sig.params.iter().filter(|p| !p.is_ptr).collect();
    let nargs = nfields + nfields + scalar_params.len();
    if nargs > 240 { return Err("too_many_oracle_words".into()); }
    let mut s = String::new();
    s.push_str("#include <stdint.h>\n#include <stdio.h>\n#include <string.h>\n");
    s.push_str(&format!("#include \"{}.c\"\n", sig.name));
    s.push_str("int main(void) {\n  char fn[128];\n  while (scanf(\"%127s\", fn) == 1) {\n");
    s.push_str("    int n = 0; if (scanf(\"%d\", &n) != 1) break;\n");
    s.push_str("    if (n < 0 || n > 256) break;\n    int64_t a[256];\n");
    s.push_str("    for (int i = 0; i < n; i++) { long long v; if (scanf(\"%lld\", &v) != 1) return 2; a[i] = (int64_t)v; }\n");
    s.push_str(&format!("    if (strcmp(fn, \"{}\") == 0 && n == {}) {{\n", sig.name, nargs));
    s.push_str(&format!("      St_{} s;\n", sig.name));
    for (i, f) in ctx.fields.iter().enumerate() {
        s.push_str(&format!("      s.{} = a[{}];\n", f, i));
    }
    let mut call_args = vec!["s".to_string()];
    for i in 0..nfields { call_args.push(format!("a[{}]", nfields + i)); }
    for (k, _p) in scalar_params.iter().enumerate() {
        call_args.push(format!("a[{}]", nfields + nfields + k));
    }
    s.push_str(&format!("      St_{} r = {}({});\n", sig.name, sig.name, call_args.join(", ")));
    s.push_str(&format!("      printf(\"ok {}\"", nfields));
    for f in &ctx.fields {
        s.push_str(&format!("); printf(\" %lld\", (long long)r.{}", f));
    }
    s.push_str("); printf(\"\\n\"); fflush(stdout);\n");
    s.push_str("    } else { printf(\"err bad-fn-or-arity\\n\"); fflush(stdout); }\n  }\n  return 0;\n}\n");
    let path = dir.join("oracle.c");
    fs::write(&path, &s).ok();
    let out = dir.join("oracle_bin");
    let st = Command::new("clang")
        .args(["-O1", "-fwrapv", "-fno-strict-overflow", "-w", &path.to_string_lossy(), "-o", &out.to_string_lossy()])
        .output();
    match st {
        Ok(o) if o.status.success() => Ok(out),
        Ok(o) => {
            let e = String::from_utf8_lossy(&o.stderr);
            fs::write(dir.join("oracle.err"), &o.stderr).ok();
            Err(format!("oracle_compile_error:{}", e.lines().find(|l| l.contains("error:")).unwrap_or("unknown").chars().take(180).collect::<String>()))
        }
        Err(e) => Err(format!("oracle_spawn_error:{e}")),
    }
}

fn run_coyote(coyote: &str, args: &[&str]) -> (bool, String, String) {
    let mut child = match Command::new(coyote).args(args)
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(c) => c,
        Err(e) => return (false, String::new(), format!("spawn failed: {e}")),
    };
    let t0 = Instant::now();
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if t0.elapsed().as_secs_f64() >= 15.0 {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => break,
        }
    }
    if timed_out {
        return (false, String::new(), "coyote_subprocess_timeout_15s".to_string());
    }
    match child.wait_with_output() {
        Ok(o) => (o.status.success(), String::from_utf8_lossy(&o.stdout).to_string(), String::from_utf8_lossy(&o.stderr).to_string()),
        Err(e) => (false, String::new(), format!("wait failed: {e}")),
    }
}

fn process_case(root: &Path, case: &str, coyote: &str) -> (usize, usize, usize) {
    let t0 = Instant::now();
    let slice_man = root.join("manifests").join(format!("{case}.slice.json"));
    let txt = match fs::read_to_string(&slice_man) {
        Ok(s) => s,
        Err(_) => return (0, 0, 0),
    };
    // Parse slice manifest minimally (functions array) using simple extraction of function objects.
    // We avoid a JSON crate: scan `"name": "...", ... "compile_ok": true/false, "error": "...", "sha256": "..."`
    let mut slices: Vec<(String, bool, String, String, String)> = Vec::new();
    let mut idx = 0usize;
    while let Some(p) = txt[idx..].find("\"name\": \"") {
        let start = idx + p + "\"name\": \"".len();
        if start > txt.len() { break; }
        let nend = match txt[start..].find('"') { Some(x) => start + x, None => break };
        let name = txt[start..nend].to_string();
        // find object end by next `"name":` or `]` after this; assume compact rows separated by "},"
        let rest = &txt[nend..];
        let obj_end = rest.find("\"score\"").and_then(|p2| rest[p2..].find('}').map(|x| p2 + x + 1)).unwrap_or(rest.len());
        let obj = &rest[..obj_end.min(rest.len())];
        let compile_ok = obj.contains("\"compile_ok\": true");
        let error = extract_json_str(obj, "\"error\": \"").unwrap_or_default();
        let sha = extract_json_str(obj, "\"sha256\": \"").unwrap_or_default();
        slices.push((name, compile_ok, error, sha, String::new()));
        idx = nend + obj_end;
        if idx >= txt.len() { break; }
    }
    let src_dir = root.join("src").join(case);
    let _ = fs::create_dir_all(&src_dir);
    let pre_dir = root.join("build/preport").join(case);
    let _ = fs::create_dir_all(&pre_dir);
    let slice_dir = root.join("slices").join(case);
    let shim_dir = root.join("shims/slices").join(case);

    let mut lifted_details = Vec::new();
    let mut blocked_rows = Vec::new();
    let mut partial_count = 0usize;
    let mut revcheck_attempted = 0usize;
    let mut revcheck_passed = 0usize;
    let mut existing_names = Vec::new();
    for (name, compile_ok, slice_err, slice_sha, _) in &slices {
        if name.is_empty() { continue; }
        if !*compile_ok {
            blocked_rows.push(format!(
                "{{\"function\": \"{}\", \"status\": \"blocked\", \"stage\": \"slice_compile\", \"diagnostic\": \"{}\"}}",
                json_escape(name), json_escape(&slice_err.chars().take(500).collect::<String>())));
            continue;
        }
        existing_names.push(name.clone());
        let slice_path = slice_dir.join(format!("{}.c", name));
        let raw = match fs::read_to_string(&slice_path) { Ok(s) => s, Err(e) => {
            blocked_rows.push(format!("{{\"function\": \"{}\", \"status\": \"blocked\", \"stage\": \"slice_read\", \"diagnostic\": \"{}\"}}", json_escape(name), json_escape(&e.to_string())));
            continue;
        }};
        // drop leading #include line
        let func = raw.lines().skip(1).collect::<Vec<_>>().join("\n");
        let (sig, body) = match parse_signature(&func) {
            Ok(x) => x,
            Err(e) => {
                blocked_rows.push(format!("{{\"function\": \"{}\", \"status\": \"blocked\", \"stage\": \"desugar\", \"diagnostic\": \"{}\"}}", json_escape(name), json_escape(&e)));
                continue;
            }
        };
        let (preport, ctx) = match generate_preport(&sig, &body) {
            Ok(x) => x,
            Err(e) => {
                blocked_rows.push(format!("{{\"function\": \"{}\", \"status\": \"blocked\", \"stage\": \"desugar\", \"diagnostic\": \"{}\"}}", json_escape(name), json_escape(&e)));
                continue;
            }
        };
        let real_transitions = ctx.ops.iter().filter(|o| o.kind != "log").count();
        if real_transitions == 0 {
            blocked_rows.push(format!("{{\"function\": \"{}\", \"status\": \"blocked\", \"stage\": \"desugar\", \"diagnostic\": \"no_lowerable_state_transition\"}}", json_escape(name)));
            continue;
        }
        let fdir = pre_dir.join(name);
        let _ = fs::create_dir_all(&fdir);
        let pre_path = fdir.join(format!("{}.c", name));
        fs::write(&pre_path, &preport).ok();
        // clang syntax sanity on preport C (outside port subset errors are diagnosed by port too)
        let cs = Command::new("clang").args(["-std=gnu11", "-fsyntax-only", "-w", &pre_path.to_string_lossy()]).output();
        if let Ok(o) = &cs {
            if !o.status.success() {
                let e = String::from_utf8_lossy(&o.stderr);
                let line = e.lines().find(|l| l.contains("error:")).unwrap_or("preport syntax error");
                blocked_rows.push(format!("{{\"function\": \"{}\", \"status\": \"blocked\", \"stage\": \"desugar\", \"diagnostic\": \"{}\"}}", json_escape(name), json_escape(&format!("preport_c_error:{}", line.chars().take(300).collect::<String>()))));
                continue;
            }
        }
        let oracle = match make_oracle(&fdir, &sig, &ctx) {
            Ok(o) => o,
            Err(e) => {
                partial_count += 1;
                blocked_rows.push(format!("{{\"function\": \"{}\", \"status\": \"partial\", \"stage\": \"oracle\", \"diagnostic\": \"{}\"}}", json_escape(name), json_escape(&e)));
                continue;
            }
        };
        let out_cy_raw = fdir.join("out.cy");
        let cases_arg = "32";
        let port_cases: usize = cases_arg.parse().unwrap_or(0);
        let (mut ok, _so, mut se) = run_coyote(coyote, &["port", pre_path.to_str().unwrap_or(""), "--oracle", oracle.to_str().unwrap_or(""), "-o", out_cy_raw.to_str().unwrap_or(""), "--cases", cases_arg, "--reversible", "--json"]);
        let mut reversible = true;
        if !ok {
            // Try reversible only if normal port failed? no, normal is primary.
            // keep error for diagnostics
        }
        if !ok {
            partial_count += 1;
            let diag = se.lines().filter(|l| !l.trim().is_empty()).take(2).collect::<Vec<_>>().join(" | ");
            blocked_rows.push(format!("{{\"function\": \"{}\", \"status\": \"partial\", \"stage\": \"port\", \"diagnostic\": \"{}\"}}", json_escape(name), json_escape(&diag.chars().take(400).collect::<String>())));
            continue;
        }
        let port_cy = fs::read_to_string(&out_cy_raw).unwrap_or_default();
        // Require real lowered body, not skeleton.
        let has_fn = port_cy.contains(&format!("host fn {}(", name)) || port_cy.contains(&format!("rev host fn {}(", name));
        let mut op_evidence = 0usize;
        for o in &ctx.ops {
            if o.kind == "mmio_read" && port_cy.contains(&format!("mmio_in_")) { op_evidence += 1; }
            else if o.kind == "mmio_write" && port_cy.contains(&format!("mmio_out_")) { op_evidence += 1; }
            else if o.kind == "barrier" && port_cy.contains("barrier_seq") { op_evidence += 1; }
            else if o.kind.starts_with("dma_") && port_cy.contains("dma_live_") { op_evidence += 1; }
            else if o.kind == "field_store" && port_cy.contains("desc_seq") { op_evidence += 1; }
            else if o.kind == "log" && port_cy.contains("log_seq") { op_evidence += 1; }
            else if o.kind == "external_call" && (port_cy.contains(&o.field) || port_cy.contains("^=")) { op_evidence += 1; }
        }
        let has_xor_transition = port_cy.contains(" ^= ") || port_cy.contains("^=");
        let has_state_return = port_cy.contains(&format!("return St_{} {{", name));
        if !has_fn || op_evidence == 0 || !has_xor_transition || !has_state_return {
            partial_count += 1;
            blocked_rows.push(format!("{{\"function\": \"{}\", \"status\": \"partial\", \"stage\": \"real_body_gate\", \"diagnostic\": \"port_output_missing_lowered_real_body evidence={}\"}}", json_escape(name), op_evidence));
            continue;
        }
        let dest = src_dir.join(format!("{}.cy", name));
        let with_caps = format!("// caps(mmio | dma | irq | alloc)\n// source slice sha256: {}\ncap mmio, dma, irq, alloc\n\n{}", slice_sha, port_cy);
        fs::write(&dest, &with_caps).ok();
        let (check_ok, check_out, check_err) = run_coyote(coyote, &["check", dest.to_str().unwrap_or("")]);
        let (caps_ok, caps_out, caps_err) = run_coyote(coyote, &["caps", dest.to_str().unwrap_or(""), "--allow=mmio,dma,irq,alloc", "--json"]);
        revcheck_attempted += 1;
        let (rev_ok0, rev_out, rev_err) = if check_ok { run_coyote(coyote, &["revcheck", dest.to_str().unwrap_or(""), "--tol", "0", "--json"]) } else { (false, String::new(), String::new()) };
        let pair_ok = rev_out.contains("\"pair\":") && rev_out.contains("max_diff\":0.000000") && rev_out.contains("\"verdict\":\"pass\"");
        let rev_ok = rev_ok0 && pair_ok;
        if rev_ok { revcheck_passed += 1; }
        if !check_ok || !caps_ok || !rev_ok {
            partial_count += 1;
            let diag = format!("check={} caps={} revcheck={}: {}", check_ok, caps_ok, rev_ok,
                [check_err, caps_err, rev_err].iter().filter(|x| !x.trim().is_empty()).take(1).cloned().collect::<Vec<_>>().join(" ").chars().take(300).collect::<String>());
            let _ = fs::remove_file(&dest);
            blocked_rows.push(format!("{{\"function\": \"{}\", \"status\": \"partial\", \"stage\": \"cy_gate\", \"diagnostic\": \"{}\"}}", json_escape(name), json_escape(&diag)));
            continue;
        }
        let props = suggest_properties(&ctx, &body);
        let ops_json = ctx.ops.iter().map(|o| format!("{{\"kind\": \"{}\", \"field\": \"{}\", \"detail\": \"{}\"}}", json_escape(&o.kind), json_escape(&o.field), json_escape(&o.detail))).collect::<Vec<_>>().join(", ");
        let fields_json = ctx.fields.iter().map(|f| format!("\"{}\"", json_escape(f))).collect::<Vec<_>>().join(", ");
        let cy_sha = sha256(with_caps.as_bytes());
        let pre_sha = sha256(preport.as_bytes());
        lifted_details.push(format!(
            "{{\"function\": \"{}\", \"status\": \"lifted\", \"cy_file\": \"{}\", \"slice_sha256\": \"{}\", \"preport_sha256\": \"{}\", \"cy_sha256\": \"{}\", \"reversible\": {}, \"port_cases\": {}, \"real_ops\": {}, \"op_evidence\": {}, \"properties\": [{}], \"state_fields\": [{}], \"ops\": [{}], \"check_ok\": {}, \"caps_ok\": {}, \"revcheck_ok\": {}, \"revcheck_pairs\": 1, \"revcheck_pair\": \"{} ↔ {}_inv\"}}",
            json_escape(name), dest.strip_prefix(root).unwrap_or(&dest).display(), slice_sha, pre_sha, cy_sha,
            reversible, port_cases, real_transitions, op_evidence,
            props.iter().map(|p| format!("\"{}\"", p)).collect::<Vec<_>>().join(", "),
            fields_json, ops_json, check_ok, caps_ok, rev_ok, json_escape(name), json_escape(name)
        ));
        eprintln!("lift {} {} LIFTED ops={} props={}", case, name, real_transitions, props.join(","));
        let _ = check_out; let _ = caps_out; let _ = rev_out; let _ = se; se = String::new(); ok = true; let _ = ok;
    }
    let lifted_count = lifted_details.len();
    // Remove stale .cy files from previous runs for functions not lifted now.
    let mut kept_names: Vec<String> = Vec::new();
    for d in &lifted_details {
        if let Some(p) = d.find("\"function\": \"") {
            let rest = &d[p + "\"function\": \"".len()..];
            if let Some(q) = rest.find('"') { kept_names.push(rest[..q].to_string()); }
        }
    }
    if let Ok(rd) = fs::read_dir(&src_dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) == Some("cy") {
                let stem = p.file_stem().and_then(|x| x.to_str()).unwrap_or("").to_string();
                if !kept_names.iter().any(|n| n == &stem) { let _ = fs::remove_file(&p); }
            }
        }
    }
    let blocked_count = blocked_rows.len() - partial_count;
    let report = format!(
        "{{\n  \"schema\": \"cyfw.lift/3\",\n  \"case_id\": \"{}\",\n  \"generic_desugar_extensions\": [\"nested_struct_field_ptr_flattening\", \"bitfield_mask_macros\", \"container_of_pointer_arg\", \"simple_switch_fallthrough_desugar\", \"reversible_xor_uncall_ready\"],\n  \"source_manifest\": \"manifests/{}.slice.json\",\n  \"slices_selected\": {},\n  \"slices_compiled\": {},\n  \"lifted_functions\": [{}],\n  \"lifted_details\": [{}],\n  \"lift_attempted\": {},\n  \"revcheck_attempted\": {},\n  \"revcheck_passed\": {},\n  \"passing\": {},\n  \"partial\": {},\n  \"blocked\": {},\n  \"skeleton_files_emitted\": false,\n  \"blocked_rows\": [{}],\n  \"wall_seconds\": {:.3}\n}}\n",
        case, case, slices.len(), existing_names.len(),
        lifted_details.iter().map(|_| "").collect::<Vec<_>>().join(""),
        lifted_details.join(",\n    "),
        existing_names.len(), revcheck_attempted, revcheck_passed,
        lifted_count, partial_count, blocked_count,
        blocked_rows.join(",\n    "),
        t0.elapsed().as_secs_f64()
    );
    // Fix lifted_functions array from lifted_details names by regex-free reconstruction.
    let mut names: Vec<String> = Vec::new();
    for d in &lifted_details {
        if let Some(p) = d.find("\"function\": \"") {
            let rest = &d[p + "\"function\": \"".len()..];
            if let Some(q) = rest.find('"') { names.push(rest[..q].to_string()); }
        }
    }
    let report = report.replace("\"lifted_functions\": []", &format!("\"lifted_functions\": [{}]", names.iter().map(|n| format!("\"{}\"", n)).collect::<Vec<_>>().join(", ")));
    fs::write(root.join("manifests").join(format!("{case}.lift.json")), report).ok();
    eprintln!("lift case {} selected={} compiled={} lifted={} partial={} blocked={} {:.2}s", case, slices.len(), existing_names.len(), lifted_count, partial_count, blocked_count, t0.elapsed().as_secs_f64());
    (lifted_count, partial_count, blocked_count)
}

fn extract_json_str(s: &str, key: &str) -> Option<String> {
    let p = s.find(key)? + key.len();
    let mut out = String::new();
    let mut esc = false;
    for c in s[p..].chars() {
        if esc { out.push(c); esc = false; continue; }
        if c == '\\' { esc = true; out.push(c); continue; }
        if c == '"' { return Some(out); }
        out.push(c);
    }
    None
}

fn main() {
    let root = PathBuf::from(env::args().nth(1).unwrap_or_else(|| ".".into()));
    let only: Option<String> = env::args().nth(2);
    let coyote = coyote_bin(&root);
    let mut cases = list_cases(&root);
    if let Some(o) = &only { cases.retain(|c| c == o); }
    // Remove stale skeleton artifacts from v1 so they cannot be counted.
    let src_root = root.join("src");
    if src_root.exists() {
        if let Ok(rd) = fs::read_dir(&src_root) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_file() && p.extension().and_then(|x| x.to_str()) == Some("cy") { let _ = fs::remove_file(&p); }
            }
        }
    }
    let _ = fs::create_dir_all(&src_root);
    let mut tl = 0usize; let mut tp = 0usize; let mut tb = 0usize;
    for case in &cases {
        let (l, p, b) = process_case(&root, case, &coyote);
        tl += l; tp += p; tb += b;
    }
    eprintln!("cy_fw_lift complete: {} cases, lifted={} partial={} blocked={}", cases.len(), tl, tp, tb);
}
