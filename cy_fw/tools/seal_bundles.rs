//! SHA-256 seal of all post-freeze lift/proof/fuzz/repro artifacts.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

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

fn walk_files(base: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(base) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            walk_files(&p, out);
        } else if ft.is_file() || ft.is_symlink() {
            if p.is_file() {
                out.push(p);
            }
        }
    }
}

fn rel_posix(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("/")
}

fn skip_path(rel: &str) -> bool {
    rel == "manifests/bundles.sha256.json" || rel == "manifests/bundles.sha256.json.sha256"
}

fn json_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c if (c as u32) > 0x7f => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    o.push_str(&format!("\\u{:04x}", u));
                }
            }
            c => o.push(c),
        }
    }
    o
}

/// Canonical sorted JSON for string maps, matching the existing seal format.
fn canonical_string_map(m: &BTreeMap<String, String>) -> String {
    let mut s = String::from("{");
    for (i, (k, v)) in m.iter().enumerate() {
        if i > 0 {
            s.push_str(", ");
        }
        s.push('"');
        s.push_str(&json_escape(k));
        s.push_str("\": \"");
        s.push_str(&json_escape(v));
        s.push('"');
    }
    s.push('}');
    s
}

fn main() {
    let root = root_of_exe();
    let mut files: BTreeMap<String, String> = BTreeMap::new();

    let sidecar_roots = [
        "src",
        "slices",
        "antiframes",
        "witnesses",
        "proofs",
        "repros",
        "results",
        "uncall",
        "manifests",
        "tools",
    ];
    for r in sidecar_roots {
        let base = root.join(r);
        if !base.exists() {
            continue;
        }
        let mut paths = Vec::new();
        walk_files(&base, &mut paths);
        paths.sort_by(|a, b| rel_posix(&root, a).cmp(&rel_posix(&root, b)));
        for p in paths {
            if p.file_name()
                .map(|n| n.to_string_lossy().ends_with(".sha256"))
                .unwrap_or(false)
            {
                continue;
            }
            let rel = rel_posix(&root, &p);
            if skip_path(&rel) {
                continue;
            }
            if r == "tools" {
                continue;
            }
            let side = p.with_file_name(format!(
                "{}.sha256",
                p.file_name().unwrap_or_default().to_string_lossy()
            ));
            match sha_file(&p) {
                Ok(h) => {
                    let _ = fs::write(&side, format!("{h}  {rel}\n"));
                }
                Err(e) => {
                    eprintln!("✗ {e}");
                    std::process::exit(1);
                }
            }
        }
    }

    let roots = [
        "src",
        "slices",
        "shims/slices",
        "shims/generated",
        "manifests",
        "results",
        "proofs",
        "repros",
        "antiframes",
        "witnesses",
        "uncall",
        "tools",
        "build/preport",
        "build/score_fixed",
    ];
    for r in roots {
        let base = root.join(r);
        if !base.exists() {
            continue;
        }
        let mut paths = Vec::new();
        walk_files(&base, &mut paths);
        paths.sort_by(|a, b| rel_posix(&root, a).cmp(&rel_posix(&root, b)));
        for p in paths {
            let rel = rel_posix(&root, &p);
            if skip_path(&rel) {
                continue;
            }
            match sha_file(&p) {
                Ok(h) => {
                    files.insert(rel, h);
                }
                Err(e) => {
                    eprintln!("✗ {e}");
                    std::process::exit(1);
                }
            }
        }
    }
    for extra in [
        "corpus_selection.json",
        "funnel_attribution_v2.json",
        "funnel_attribution_v3.json",
        "Makefile",
        "README.md",
        "build/verify_proof",
    ] {
        let p = root.join(extra);
        if p.exists() {
            match sha_file(&p) {
                Ok(h) => {
                    files.insert(extra.to_string(), h);
                }
                Err(e) => {
                    eprintln!("✗ {e}");
                    std::process::exit(1);
                }
            }
        }
    }

    let root_sha = sha256(canonical_string_map(&files).as_bytes());
    let sealed_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str(&format!("  \"file_count\": {},\n", files.len()));
    out.push_str("  \"files\": {\n");
    let total = files.len();
    for (i, (k, v)) in files.iter().enumerate() {
        out.push_str(&format!(
            "    \"{}\": \"{}\"{}\n",
            json_escape(k),
            json_escape(v),
            if i + 1 == total { "" } else { "," }
        ));
    }
    out.push_str("  },\n");
    out.push_str(&format!("  \"root_sha256\": \"{}\",\n", root_sha));
    out.push_str("  \"schema\": \"cyfw.bundle_seal/5\",\n");
    out.push_str(&format!("  \"sealed_at_unix\": {}\n", sealed_at));
    out.push_str("}\n");

    let bundle_path = root.join("manifests").join("bundles.sha256.json");
    if let Err(e) = fs::write(&bundle_path, out) {
        eprintln!("✗ {}: {e}", bundle_path.display());
        std::process::exit(1);
    }
    match sha_file(&bundle_path) {
        Ok(h) => {
            let side = root
                .join("manifests")
                .join("bundles.sha256.json.sha256");
            if let Err(e) = fs::write(&side, format!("{h}  manifests/bundles.sha256.json\n")) {
                eprintln!("✗ {e}");
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("✗ {e}");
            std::process::exit(1);
        }
    }
    println!(
        "sealed {} bundle files (includes tools/Makefile/README); root={}",
        files.len(),
        &root_sha[..16.min(root_sha.len())]
    );
}
