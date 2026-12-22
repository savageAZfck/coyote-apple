//! cy_fw_synth_headers — iterative clang-diagnostic-driven kernel shim synthesis.
//!
//! Reads only frozen/<case_id>/ and writes only shims/generated/<case_id>/.
//! Never edits frozen files. Never reads ground_truth/. Reports exact remaining
//! diagnostics instead of pretending the translation unit compiled.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const MAX_ITERS: usize = 40;
const CLANG_TIMEOUT_SECS: u64 = 12;

fn list_cases(root: &Path) -> Vec<String> {
    let mut v = Vec::new();
    if let Ok(rd) = fs::read_dir(root.join("manifests")) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if let Some(cid) = n.strip_suffix(".sha256.json") {
                if root.join("frozen").join(cid).is_dir() {
                    v.push(cid.to_string());
                }
            }
        }
    }
    v.sort();
    v
}

fn find_target(root: &Path, case: &str) -> Option<PathBuf> {
    let dir = root.join("frozen").join(case);
    let mut cs = Vec::new();
    for e in fs::read_dir(&dir).ok()? {
        let p = e.ok()?.path();
        if p.extension().and_then(|x| x.to_str()) == Some("c") {
            cs.push(p);
        }
    }
    cs.sort();
    cs.into_iter().next()
}


fn stub_body(rel: &str) -> String {
    let guard = rel
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' })
        .collect::<String>();
    format!("#ifndef CYFW_STUB_{guard}\n#define CYFW_STUB_{guard}\n#endif\n")
}

// Pre-seed stubs for includes that clang may not reach before -ferror-limit
// (e.g. trace/define_trace.h) and for parent-relative includes ("../x.h")
// resolved via the generated -I directory. Never touches frozen/.
fn precreate_missing_includes(frozen_dir: &Path, outdir: &Path, inc: &Path) {
    let mut local_names: BTreeSet<String> = BTreeSet::new();
    let mut files: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = fs::read_dir(frozen_dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                if let Some(n) = p.file_name() { local_names.insert(n.to_string_lossy().to_string()); }
                if matches!(p.extension().and_then(|x| x.to_str()), Some("c") | Some("h")) {
                    files.push(p);
                }
            }
        }
    }
    for p in files {
        let text = fs::read_to_string(&p).unwrap_or_default();
        for line in text.lines() {
            let t = line.trim_start();
            let rest = if let Some(r) = t.strip_prefix("#include") { r.trim_start() }
                else if let Some(r) = t.strip_prefix("# include") { r.trim_start() }
                else { continue };
            let h: String = if rest.starts_with('<') {
                match rest.find('>') { Some(i) => rest[1..i].to_string(), None => continue }
            } else if rest.starts_with('"') {
                match rest[1..].find('"') { Some(i) => rest[1..1 + i].to_string(), None => continue }
            } else { continue };
            if h.is_empty() || h.starts_with('/') || h.contains('\\') { continue; }
            if let Some(base) = h.strip_prefix("../") {
                if base.contains('/') { continue; }
                if base.chars().all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c)) {
                    let dst = outdir.join(base);
                    if !dst.exists() {
                        let _ = fs::write(&dst, stub_body(base));
                    }
                }
                continue;
            }
            if !h.contains('/') { continue; }
            if h.starts_with("sys/") || h.starts_with("arpa/") || h.starts_with("netinet/")
                || h.starts_with("machine/") || h.starts_with("bits/") || h.starts_with("x86_64-")
                || h.starts_with("darwin/") { continue; }
            let base = h.rsplit('/').next().unwrap_or(&h);
            if local_names.contains(base) || local_names.contains(&h) { continue; }
            if h.chars().all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c)) {
                let dst = inc.join(&h);
                if !dst.exists() {
                    if let Some(par) = dst.parent() { let _ = fs::create_dir_all(par); }
                    let _ = fs::write(&dst, stub_body(&h));
                }
            }
        }
    }
}

struct Added {
    headers: Vec<String>,
    types: Vec<String>,
    funcs: Vec<String>,
    members: Vec<String>,
}

fn sanitize_header(inc: &str) -> Option<PathBuf> {
    let s = inc.trim();
    if s.is_empty() || s.starts_with('/') || s.contains("..") || s.contains('\\') {
        return None;
    }
    let safe = s.chars().all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c));
    if !safe {
        return None;
    }
    Some(PathBuf::from(s))
}

fn run_clang(root: &Path, case: &str, shim: &Path, inc: &Path, target: &Path) -> (bool, String) {
    let out = Command::new("clang")
        .arg("-std=gnu11")
        .arg("-fsyntax-only")
        .arg("-w")
        .arg("-ferror-limit=200")
        .arg("-include")
        .arg(shim)
        .arg("-I")
        .arg(inc)
        .arg(target)
        .current_dir(root)
        .output();
    match out {
        Ok(o) => {
            let err = String::from_utf8_lossy(&o.stderr).to_string();
            (o.status.success(), err)
        }
        Err(e) => {
            let _ = case;
            (false, format!("clang spawn failed: {e}\n"))
        }
    }
}

fn between<'a>(line: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let a = line.find(start)? + start.len();
    let b = line[a..].find(end)? + a;
    Some(&line[a..b])
}

fn main() {
    let root = PathBuf::from(
        env::args()
            .nth(1)
            .unwrap_or_else(|| env::current_dir().unwrap().to_string_lossy().to_string()),
    );
    let only: Option<String> = env::args().nth(2);
    let base_shim = fs::read_to_string(root.join("shims/linux_kernel_shim.h"))
        .expect("read shims/linux_kernel_shim.h");
    let mut cases = list_cases(&root);
    if let Some(o) = &only {
        cases.retain(|c| c == o);
    }
    let hooks_src = r#"/* generated deterministic fault-injection hooks (cy-fw) */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "linux_kernel_shim.h"

struct cyfw_fault_state cyfw_faults;
static unsigned long long cyfw_alloc_step;
void *cyfw_kmalloc(size_t n) {
    cyfw_alloc_step++;
    if (cyfw_faults.alloc_fail_step && cyfw_alloc_step == cyfw_faults.alloc_fail_step) return NULL;
    return malloc(n ? n : 1);
}
void *cyfw_kzalloc(size_t n) {
    cyfw_alloc_step++;
    if (cyfw_faults.alloc_fail_step && cyfw_alloc_step == cyfw_faults.alloc_fail_step) return NULL;
    void *p = calloc(1, n ? n : 1);
    return p;
}
void cyfw_kfree(const void *p) { free((void *)p); }
void *cyfw_dma_alloc_coherent(size_t n, dma_addr_t *h) {
    void *p = cyfw_kzalloc(n);
    if (h) *h = (dma_addr_t)(uintptr_t)p;
    return p;
}
void cyfw_dma_free_coherent(void *v, size_t n, dma_addr_t h) { (void)n; (void)h; cyfw_kfree(v); }
dma_addr_t cyfw_dma_map_single(void *p, size_t s) { return (dma_addr_t)(uintptr_t)p ^ (dma_addr_t)s; }
void cyfw_dma_unmap_single(dma_addr_t a, size_t s) { (void)a; (void)s; }
dma_addr_t cyfw_dma_map_page(size_t s) { return 0x1000ULL + s; }
int cyfw_dma_map_sg(int n) { return n; }
void cyfw_dma_unmap_sg(int n) { (void)n; }
u8 cyfw_readb(const volatile void *a) { return a ? *(const volatile u8 *)a : 0; }
u16 cyfw_readw(const volatile void *a) { return a ? *(const volatile u16 *)a : 0; }
u32 cyfw_readl(const volatile void *a) { return a ? *(const volatile u32 *)a : 0; }
u64 cyfw_readq(const volatile void *a) { return a ? *(const volatile u64 *)a : 0; }
void cyfw_writeb(u8 v, volatile void *a) { if (a) *(volatile u8 *)a = v; }
void cyfw_writew(u16 v, volatile void *a) { if (a) *(volatile u16 *)a = v; }
void cyfw_writel(u32 v, volatile void *a) { if (a) *(volatile u32 *)a = v; }
void cyfw_writeq(u64 v, volatile void *a) { if (a) *(volatile u64 *)a = v; }
"#;

    let mut summaries = Vec::new();
    for case in &cases {
        let t0 = Instant::now();
        let target = match find_target(&root, case) {
            Some(t) => t,
            None => continue,
        };
        let outdir = root.join("shims/generated").join(case);
        let inc = outdir.join("inc");
        let _ = fs::remove_dir_all(&outdir);
        fs::create_dir_all(&inc).unwrap();
        fs::write(outdir.join("cyfw_hooks.c"), hooks_src).unwrap();
        precreate_missing_includes(&root.join("frozen").join(case), &outdir, &inc);
        let shim = outdir.join("linux_kernel_shim.h");
        let mut shim_text = base_shim.clone();
        // Base declarations for fault-injection structs live in the shim; no extras yet.
        fs::write(&shim, &shim_text).unwrap();

        let mut add = Added { headers: vec![], types: vec![], funcs: vec![], members: vec![], };
        let mut iterations = 0usize;
        let mut last_err = String::new();
        let mut syntax_ok = false;
        for it in 0..MAX_ITERS {
            iterations = it + 1;
            let (ok, err) = run_clang(&root, case, &shim, &inc, &target);
            syntax_ok = ok;
            last_err = err;
            if ok { break; }
            let mut changed = false;
            let mut new_headers = BTreeSet::new();
            let mut new_types = BTreeSet::new();
            let mut new_funcs = BTreeSet::new();
            let mut new_members: BTreeSet<(String, String)> = BTreeSet::new();

            for line in last_err.lines() {
                if line.contains("file not found") {
                    if let Some(h) = between(line, "'", "' file not found") {
                        if let Some(rel) = sanitize_header(h) {
                            let p = inc.join(&rel);
                            if !p.exists() {
                                if let Some(par) = p.parent() { fs::create_dir_all(par).ok(); }
                                let guard = rel.to_string_lossy()
                                    .chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' })
                                    .collect::<String>();
                                let body = format!("#ifndef CYFW_STUB_{guard}\n#define CYFW_STUB_{guard}\n#endif\n");
                                if fs::write(&p, body).is_ok() {
                                    new_headers.insert(h.to_string());
                                    changed = true;
                                }
                            }
                        }
                    }
                } else if line.contains("unknown type name '") {
                    if let Some(t) = between(line, "unknown type name '", "'") {
                        if t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                            && !t.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(true)
                            && !add.types.contains(&t.to_string())
                        {
                            new_types.insert(t.to_string());
                        }
                    }
                } else if line.contains("call to undeclared function '") {
                    if let Some(f) = between(line, "call to undeclared function '", "'") {
                        if f.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                            && !add.funcs.contains(&f.to_string())
                        {
                            new_funcs.insert(f.to_string());
                        }
                    }
                } else if line.contains("field has incomplete type '") {
                    if let Some(t) = between(line, "field has incomplete type '", "'") {
                        if let Some(name) = t.strip_prefix("struct ").or_else(|| t.strip_prefix("union ")) {
                            if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                                && !add.types.contains(&format!("{}_incomplete", name))
                            {
                                new_types.insert(format!("__cyfw_incomplete__{t}"));
                            }
                        }
                    }
                } else if line.contains("no member named '") {
                    if let Some(m) = between(line, "no member named '", "'") {
                        if m.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                            if let Some(st) = between(line, "in 'struct ", "'").or_else(|| between(line, "in 'union ", "'")) {
                                new_members.insert((st.to_string(), m.to_string()));
                            }
                        }
                    }
                }
            }
            if !new_types.is_empty() {
                for t in &new_types {
                    if let Some(rest) = t.strip_prefix("__cyfw_incomplete__") {
                        let kind = if rest.starts_with("union ") { "union" } else { "struct" };
                        let name = rest.split_once(' ').map(|x| x.1).unwrap_or(rest);
                        if !add.types.contains(&t.clone()) {
                            writeln!(shim_text, "\n{} {} {{ unsigned long __cyfw_dummy; }};", kind, name).ok();
                            add.types.push(t.clone());
                            changed = true;
                        }
                    } else {
                        writeln!(shim_text, "typedef unsigned long {};", t).ok();
                        add.types.push(t.clone());
                        changed = true;
                    }
                }
            }
            for (st, mem) in &new_members {
                let key = format!("{}.{}", st, mem);
                if !add.members.contains(&key) {
                    // Cannot reopen a struct without knowing whether it was already
                    // defined; record as a classified blocker instead of corrupting C.
                    add.members.push(key);
                }
            }
            if !new_funcs.is_empty() {
                for f in &new_funcs {
                    writeln!(shim_text, "extern unsigned long {}();", f).ok();
                    add.funcs.push(f.clone());
                    changed = true;
                }
            }
            if changed {
                fs::write(&shim, &shim_text).unwrap();
            }
            for h in new_headers { add.headers.push(h); }
            if !changed { break; }
        }
        last_err = if syntax_ok { String::new() } else { last_err };
        let err_lines: Vec<&str> = last_err.lines().filter(|l| l.contains("error:")).take(12).collect();
        let total_errors = last_err.lines().filter(|l| l.contains("error:")).count();
        let summary = format!(
            "{{\n  \"schema\": \"cyfw.header_synth/1\",\n  \"case_id\": \"{}\",\n  \"target\": \"{}\",\n  \"iterations\": {},\n  \"syntax_only_ok\": {},\n  \"stub_headers_created\": {},\n  \"synthesized_types\": {},\n  \"synthesized_functions\": {},\n  \"unresolved_member_diagnostics\": {},\n  \"remaining_error_count\": {},\n  \"remaining_errors_sample\": {},\n  \"wall_seconds\": {:.3}\n}}\n",
            case,
            target.strip_prefix(&root).unwrap_or(&target).display(),
            iterations,
            syntax_ok,
            add.headers.len(),
            add.types.len(),
            add.funcs.len(),
            add.members.len(),
            total_errors,
            serde_escape_list(&err_lines),
            t0.elapsed().as_secs_f64()
        );
        fs::write(outdir.join("synth_manifest.json"), summary).unwrap();
        summaries.push((case.clone(), syntax_ok, total_errors, t0.elapsed().as_secs_f64()));
        eprintln!("synth {} syntax_ok={} errors={} {:.2}s", case, syntax_ok, total_errors, t0.elapsed().as_secs_f64());
    }
    let ok = summaries.iter().filter(|x| x.1).count();
    eprintln!("synth complete: {}/{} syntax-only clean", ok, summaries.len());
}

fn serde_escape_list(xs: &[&str]) -> String {
    let mut s = String::from("[");
    for (i, x) in xs.iter().enumerate() {
        if i > 0 { s.push_str(", "); }
        s.push('"');
        for c in x.chars() {
            match c {
                '"' => s.push_str("\\\""),
                '\\' => s.push_str("\\\\"),
                '\n' => s.push_str("\\n"),
                '\r' => {}
                c if (c as u32) < 0x20 => s.push(' '),
                c => s.push(c),
            }
        }
        s.push('"');
    }
    s.push(']');
    s
}
