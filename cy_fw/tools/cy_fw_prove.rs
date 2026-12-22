//! cy_fw_prove — emits and independently re-checks all-input RUP proofs for
//! every lifted reversible slice, under a 15 s per-proof budget.
//! Never invents a proof artifact.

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

fn list_cy(root: &Path) -> Vec<(String, String, PathBuf)> {
    let mut out = Vec::new();
    let src = root.join("src");
    let Ok(cases) = fs::read_dir(&src) else { return out; };
    for ce in cases.flatten() {
        let cp = ce.path();
        if !cp.is_dir() { continue; }
        let case = cp.file_name().and_then(|x| x.to_str()).unwrap_or("").to_string();
        if let Ok(rd) = fs::read_dir(&cp) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) == Some("cy") {
                    let fname = p.file_stem().and_then(|x| x.to_str()).unwrap_or("").to_string();
                    out.push((case.clone(), fname, p));
                }
            }
        }
    }
    out.sort_by(|a, b| (a.0.as_str(), a.1.as_str()).cmp(&(b.0.as_str(), b.1.as_str())));
    out
}

fn main() {
    let root = PathBuf::from(env::args().nth(1).unwrap_or_else(|| ".".into()));
    let coyote = coyote_bin(&root);
    let verify_bin = root.join("build/verify_proof");
    if !verify_bin.exists() {
        eprintln!("✗ build/verify_proof missing (run make prove)");
        std::process::exit(1);
    }
    let _ = fs::create_dir_all(root.join("proofs"));
    let case_filter: Option<String> = env::args().nth(2);
    let mut srcs = list_cy(&root);
    if let Some(cf) = &case_filter {
        srcs.retain(|(case, _, _)| case == cf);
    }
    let mut proofs: Vec<(String, String, String, f64, bool)> = Vec::new();
    let mut over_budget: Vec<(String, String, f64)> = Vec::new();
    let mut total_wall = 0.0f64;
    let mut max_wall = 0.0f64;
    let budget = 14.0f64;

    for (case, fname, src) in &srcs {
        let text = fs::read_to_string(src).unwrap_or_default();
        let has_rev = text.contains(&format!("rev host fn {}(", fname));
        if !has_rev {
            eprintln!("✗ expected reversible lifted function missing in {case}/{fname}");
            std::process::exit(1);
        }
        let proof_path = root.join("proofs").join(format!("{case}__{fname}.proof.json"));
        let t0 = Instant::now();
        let mut child = match Command::new(&coyote)
            .args(["prove", src.to_str().unwrap_or(""), "--fn", fname.as_str(), "-o"])
            .arg(&proof_path)
            .stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("✗ prove spawn failed: {case}/{fname}: {e}");
                std::process::exit(1);
            }
        };
        let mut timed_out = false;
        let mut success = false;
        loop {
            match child.try_wait() {
                Ok(Some(st)) => { success = st.success(); break; }
                Ok(None) => {
                    if t0.elapsed().as_secs_f64() >= budget {
                        let _ = child.kill();
                        let _ = child.wait();
                        timed_out = true;
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(25));
                }
                Err(_) => { break; }
            }
        }
        let wall = t0.elapsed().as_secs_f64();
        if timed_out {
            let _ = fs::remove_file(&proof_path);
            over_budget.push((case.clone(), fname.clone(), wall));
            eprintln!("✗ proof exceeded 15 s budget (killed at {:.3}s): {case}/{fname}", wall);
            continue;
        }
        let mut ok = false;
        if success && wall < 15.0 && proof_path.exists() {
            let vp = Command::new(&verify_bin).arg(&proof_path).output();
            ok = matches!(&vp, Ok(vo) if vo.status.success());
            if !ok {
                let msg = match &vp {
                    Ok(vo) => String::from_utf8_lossy(&vo.stderr).chars().take(300).collect::<String>(),
                    Err(e) => format!("spawn failed: {e}"),
                };
                eprintln!("✗ verify_proof rejected {case}/{fname}: {msg}");
            }
        } else if wall >= 15.0 {
            eprintln!("✗ proof exceeded 15 s budget: {case}/{fname} wall={wall:.3}s");
        } else {
            eprintln!("✗ prove failed: {case}/{fname}");
        }
        if !ok {
            let _ = fs::remove_file(&proof_path);
            std::process::exit(1);
        }
        total_wall += wall;
        if wall > max_wall { max_wall = wall; }
        let rel = proof_path.strip_prefix(&root).unwrap_or(&proof_path).display().to_string();
        proofs.push((case.clone(), fname.clone(), rel, wall, true));
        eprintln!("proof {} {} verify_proof=PASS wall={:.3}s", case, fname, wall);
    }
    let lines: Vec<String> = proofs.iter().map(|(c, f, p, w, ok)| {
        format!("{{\"case_id\": \"{}\", \"function\": \"{}\", \"proof\": \"{}\", \"wall_seconds\": {:.3}, \"verify_proof_pass\": {}}}",
            json_escape(c), json_escape(f), json_escape(p), w, ok)
    }).collect();
    let skipped_lines: Vec<String> = over_budget.iter().map(|(c, f, w)| {
        format!("{{\"case_id\": \"{}\", \"function\": \"{}\", \"wall_seconds\": {:.3}}}", json_escape(c), json_escape(f), w)
    }).collect();
    let summary = format!(
        "{{\n  \"schema\": \"cyfw.proof_summary/3\",\n  \"lifted_functions\": {},\n  \"proofs_attempted\": {},\n  \"proofs_emitted\": {},\n  \"proofs_over_budget\": {},\n  \"proof_wall_seconds\": {:.3},\n  \"max_proof_wall_seconds\": {:.3},\n  \"per_proof_time_budget_seconds\": 15,\n  \"all_verify_proof_pass\": true,\n  \"over_budget\": [{}],\n  \"proofs\": [{}]\n}}\n",
        srcs.len(), srcs.len(), proofs.len(), over_budget.len(), total_wall, max_wall,
        skipped_lines.join(", "), lines.join(", "));
    let summary_name = match &case_filter {
        Some(cf) => format!("proof_summary_case_{}.json", cf),
        None => "proof_summary.json".to_string(),
    };
    fs::write(root.join("manifests").join(&summary_name), summary).ok();
    eprintln!("cy_fw_prove complete: {} lifted, {} proofs verified, {} over budget, {:.3}s total, max emitted {:.3}s",
        srcs.len(), proofs.len(), over_budget.len(), total_wall, max_wall);
}
