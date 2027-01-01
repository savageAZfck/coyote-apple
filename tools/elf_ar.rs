//! Minimal GNU `ar` archive writer for host cross-builds.
//!
//! macOS `/usr/bin/ar` silently drops ELF objects (it only indexes Mach-O),
//! producing empty archives. This tool handles the `ar cqD ...`, `ar cq ...`,
//! and `ar s ...` invocations that `cc-rs` issues when building C
//! dependencies for Linux targets from a macOS host. Archives use the GNU
//! format with a long-name table; no symbol index is written because
//! `rust-lld` resolves members by sequential scan.
//!
//! Usage: `elf_ar <flags> <archive> [objects...]`

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn header(name: &str, size: usize) -> Vec<u8> {
    let mut h = Vec::with_capacity(60);
    h.extend_from_slice(format!("{:<16}", name).as_bytes());
    h.extend_from_slice(format!("{:<12}", 0).as_bytes());
    h.extend_from_slice(format!("{:<6}", 0).as_bytes());
    h.extend_from_slice(format!("{:<6}", 0).as_bytes());
    h.extend_from_slice(format!("{:<8}", "100644").as_bytes());
    h.extend_from_slice(format!("{:<10}", size).as_bytes());
    h.extend_from_slice(b"`\n");
    debug_assert_eq!(h.len(), 60);
    h
}

fn parse_archive(data: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    if data.is_empty() {
        return Ok(Vec::new());
    }
    if !data.starts_with(b"!<arch>\n") {
        return Ok(Vec::new());
    }
    let mut pos = 8usize;
    let mut strtab: Vec<u8> = Vec::new();
    let mut members: Vec<(String, Vec<u8>)> = Vec::new();
    while pos + 60 <= data.len() {
        let hdr = &data[pos..pos + 60];
        let raw_name = String::from_utf8_lossy(&hdr[0..16]).trim_end().to_string();
        let size_s = String::from_utf8_lossy(&hdr[48..58]).trim().to_string();
        let size: usize = size_s
            .parse()
            .map_err(|_| format!("bad archive member size {size_s:?}"))?;
        let start = pos + 60;
        let end = start + size;
        if end > data.len() {
            return Err("truncated archive".into());
        }
        let body = &data[start..end];
        if raw_name == "//" {
            strtab = body.to_vec();
        } else if raw_name == "/" || raw_name == "/SYM64/" || raw_name == "__.SYMDEF" || raw_name == "__.SYMDEF SORTED" {
            // symbol table — not preserved
        } else if let Some(rest) = raw_name.strip_prefix('/') {
            let off: usize = rest
                .trim_end_matches('/')
                .parse()
                .map_err(|_| format!("bad long name offset {raw_name:?}"))?;
            if off < strtab.len() {
                let tail = &strtab[off..];
                let len = tail
                    .iter()
                    .position(|&b| b == b'/' || b == b'\n')
                    .unwrap_or(tail.len());
                let name = String::from_utf8_lossy(&tail[..len]).into_owned();
                members.push((name, body.to_vec()));
            }
        } else if let Some(rest) = raw_name.strip_prefix("#1/") {
            let n: usize = rest.parse().unwrap_or(0);
            if n <= body.len() {
                let name = String::from_utf8_lossy(&body[..n]).into_owned();
                members.push((name, body[n..].to_vec()));
            }
        } else {
            let name = raw_name.trim_end_matches('/').to_string();
            members.push((name, body.to_vec()));
        }
        pos = end + (size & 1);
    }
    Ok(members)
}

fn write_archive(path: &PathBuf, members: &[(String, Vec<u8>)]) -> Result<(), String> {
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"!<arch>\n");
    // GNU long-name string table.
    let mut strtab: Vec<u8> = Vec::new();
    let mut offsets: Vec<Option<usize>> = Vec::new();
    for (name, _) in members {
        let needs_long = name.len() > 15 || name.contains(' ');
        if needs_long {
            offsets.push(Some(strtab.len()));
            strtab.extend_from_slice(name.as_bytes());
            strtab.extend_from_slice(b"/\n");
        } else {
            offsets.push(None);
        }
    }
    if !strtab.is_empty() {
        out.extend_from_slice(&header("//", strtab.len()));
        out.extend_from_slice(&strtab);
        if strtab.len() % 2 == 1 {
            out.push(b'\n');
        }
    }
    for ((name, body), off) in members.iter().zip(offsets.iter()) {
        let name_field = match off {
            Some(o) => format!("/{}", o),
            None => format!("{}/", name),
        };
        let h = header(&name_field, body.len());
        out.extend_from_slice(&h);
        out.extend_from_slice(body);
        if body.len() % 2 == 1 {
            out.push(b'\n');
        }
    }
    fs::write(path, out).map_err(|e| format!("{}: {e}", path.display()))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0usize;
    let mut flags = String::new();
    let mut files: Vec<String> = Vec::new();
    while i < args.len() {
        let a = &args[i];
        if i == 0 && (a.starts_with('-') || a.chars().all(|c| c.is_ascii_alphabetic())) {
            flags.push_str(a.trim_start_matches('-'));
            i += 1;
            continue;
        }
        files.push(a.clone());
        i += 1;
    }
    if files.is_empty() {
        eprintln!("elf_ar: missing archive path");
        exit(2);
    }
    let archive = PathBuf::from(&files[0]);
    let objs = &files[1..];
    let mut members = match fs::read(&archive) {
        Ok(d) => parse_archive(&d).unwrap_or_else(|e| {
            eprintln!("elf_ar: {}: {e}", archive.display());
            Vec::new()
        }),
        Err(_) => Vec::new(),
    };
    for obj in objs {
        let data = match fs::read(obj) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("elf_ar: {obj}: {e}");
                exit(1);
            }
        };
        let name = PathBuf::from(obj)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| obj.clone());
        if let Some(slot) = members.iter_mut().find(|(n, _)| *n == name) {
            slot.1 = data;
        } else {
            members.push((name, data));
        }
    }
    if let Err(e) = write_archive(&archive, &members) {
        eprintln!("elf_ar: {e}");
        exit(1);
    }
    let _ = flags;
}
