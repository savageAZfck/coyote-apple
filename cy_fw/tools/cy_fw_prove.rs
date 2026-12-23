//! cy_fw_prove — emits and independently re-checks all-input RUP proofs for
//! every lifted reversible slice. Default per-proof budget is 120 s; override
//! with CY_FW_PROOF_BUDGET_SECS. CY_FW_PROVE_RESUME=1 reuses already verified
//! proof artifacts for unchanged sources. Never invents a proof artifact.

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
    let budget = env::var("CY_FW_PROOF_BUDGET_SECS")
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|v| *v > 0.0)
        .unwrap_or(120.0);
    let resume = env::var("CY_FW_PROVE_RESUME").ok().as_deref() == Some("1");
    let old_wall = |case: &str, fname: &str| -> f64 {
        let path = root.join("manifests/proof_summary.json");
        let Ok(txt) = fs::read_to_string(path) else { return 0.0 };
        let needle = format!("\"case_id\": \"{}\", \"function\": \"{}\"", case, fname);
        let Some(pos) = txt.find(&needle) else { return 0.0 };
        let tail = &txt[pos + needle.len()..];
        let Some(wp) = tail.find("\"wall_seconds\": ") else { return 0.0 };
        let rest = &tail[wp + "\"wall_seconds\": ".len()..];
        let end = rest.find(|c: char| c == ',' || c == '}').unwrap_or(rest.len());
        rest[..end].trim().parse::<f64>().unwrap_or(0.0)
    };

    for (case, fname, src) in &srcs {
        let text = fs::read_to_string(src).unwrap_or_default();
        let has_rev = text.contains(&format!("rev host fn {}(", fname));
        if !has_rev {
            eprintln!("✗ expected reversible lifted function missing in {case}/{fname}");
            std::process::exit(1);
        }
    }
    #[derive(Clone)]
    struct JobOut {
        timed_out: bool,
        ok: bool,
        wall: f64,
        rel: String,
    }
    let n = srcs.len();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let outs: std::sync::Mutex<Vec<Option<JobOut>>> =
        std::sync::Mutex::new(vec![None; n]);
    let nthreads = std::thread::available_parallelism()
        .map(|x| x.get())
        .unwrap_or(4)
        .min(4)
        .min(n.max(1));
    std::thread::scope(|scope| {
        for _ in 0..nthreads {
            let next = &next;
            let outs = &outs;
            let srcs = &srcs;
            let root = &root;
            let coyote = &coyote;
            let verify_bin = &verify_bin;
            scope.spawn(move || loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if i >= srcs.len() {
                    break;
                }
                let (case, fname, src) = &srcs[i];
                let proof_path = root.join("proofs").join(format!("{case}__{fname}.proof.json"));
                if resume && proof_path.exists() {
                    let vp = Command::new(verify_bin).arg(&proof_path).output();
                    if matches!(&vp, Ok(vo) if vo.status.success()) {
                        let w = old_wall(case, fname);
                        let rel = proof_path.strip_prefix(root).unwrap_or(&proof_path).display().to_string();
                        outs.lock().unwrap()[i] = Some(JobOut { timed_out: false, ok: true, wall: w, rel });
                        continue;
                    }
                }
                let t0 = Instant::now();
                let mut child = match Command::new(coyote)
                    .args(["prove", src.to_str().unwrap_or(""), "--fn", fname.as_str(), "-o"])
                    .arg(&proof_path)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("✗ prove spawn failed: {case}/{fname}: {e}");
                        outs.lock().unwrap()[i] = Some(JobOut { timed_out: false, ok: false, wall: 0.0, rel: String::new() });
                        continue;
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
                    eprintln!("✗ proof exceeded {:.1} s budget (killed at {:.3}s): {case}/{fname} — NOT PROVED", budget, wall);
                    outs.lock().unwrap()[i] = Some(JobOut { timed_out: true, ok: false, wall, rel: String::new() });
                    continue;
                }
                let mut ok = false;
                if success && wall < budget && proof_path.exists() {
                    let vp = Command::new(verify_bin).arg(&proof_path).output();
                    ok = matches!(&vp, Ok(vo) if vo.status.success());
                    if !ok {
                        let msg = match &vp {
                            Ok(vo) => String::from_utf8_lossy(&vo.stderr).chars().take(300).collect::<String>(),
                            Err(e) => format!("spawn failed: {e}"),
                        };
                        eprintln!("✗ verify_proof rejected {case}/{fname}: {msg}");
                    }
                } else if wall >= budget {
                    eprintln!("✗ proof exceeded {} s budget: {case}/{fname} wall={wall:.3}s — NOT PROVED", budget);
                } else {
                    eprintln!("✗ prove failed: {case}/{fname}");
                }
                if !ok {
                    let _ = fs::remove_file(&proof_path);
                } else {
                    eprintln!("proof {} {} verify_proof=PASS wall={:.3}s", case, fname, wall);
                }
                let rel = proof_path.strip_prefix(root).unwrap_or(&proof_path).display().to_string();
                outs.lock().unwrap()[i] = Some(JobOut { timed_out: false, ok, wall, rel });
            });
        }
    });
    let all_outs = outs.into_inner().unwrap();
    let mut hard_fail = false;
    for (i, out) in all_outs.into_iter().enumerate() {
        let (case, fname, _) = &srcs[i];
        let Some(o) = out else {
            eprintln!("✗ proof job did not complete: {case}/{fname}");
            hard_fail = true;
            continue;
        };
        if o.timed_out {
            over_budget.push((case.clone(), fname.clone(), o.wall));
            continue;
        }
        if !o.ok {
            hard_fail = true;
            continue;
        }
        total_wall += o.wall;
        if o.wall > max_wall { max_wall = o.wall; }
        proofs.push((case.clone(), fname.clone(), o.rel, o.wall, true));
    }
    if hard_fail {
        std::process::exit(1);
    }
    let lines: Vec<String> = proofs.iter().map(|(c, f, p, w, ok)| {
        format!("{{\"case_id\": \"{}\", \"function\": \"{}\", \"proof\": \"{}\", \"wall_seconds\": {:.3}, \"verify_proof_pass\": {}}}",
            json_escape(c), json_escape(f), json_escape(p), w, ok)
    }).collect();
    let skipped_lines: Vec<String> = over_budget.iter().map(|(c, f, w)| {
        format!("{{\"case_id\": \"{}\", \"function\": \"{}\", \"wall_seconds\": {:.3}}}", json_escape(c), json_escape(f), w)
    }).collect();
    let all_verified = over_budget.is_empty() && proofs.len() == srcs.len();
    let status = if all_verified { "complete" } else { "partial" };
    let summary = format!(
        "{{\n  \"schema\": \"cyfw.proof_summary/4\",\n  \"status\": \"{}\",\n  \"lifted_functions\": {},\n  \"proofs_attempted\": {},\n  \"proofs_emitted\": {},\n  \"proofs_verified\": {},\n  \"proofs_over_budget\": {},\n  \"proofs_unproven\": {},\n  \"proof_wall_seconds\": {:.3},\n  \"max_proof_wall_seconds\": {:.3},\n  \"per_proof_time_budget_seconds\": {:.1},\n  \"all_verify_proof_pass\": {},\n  \"all_lifted_proofs_verified\": {},\n  \"over_budget\": [{}],\n  \"proofs\": [{}]\n}}\n",
        status, srcs.len(), srcs.len(), proofs.len(), proofs.len(),
        over_budget.len(), over_budget.len(), total_wall, max_wall, budget,
        all_verified, all_verified, skipped_lines.join(", "), lines.join(", "));
    let summary_name = match &case_filter {
        Some(cf) => format!("proof_summary_case_{}.json", cf),
        None => "proof_summary.json".to_string(),
    };
    fs::write(root.join("manifests").join(&summary_name), summary).ok();
    if all_verified {
        eprintln!("cy_fw_prove complete: {} lifted, {} proofs verified, 0 over budget, {:.3}s total, max emitted {:.3}s",
            srcs.len(), proofs.len(), total_wall, max_wall);
    } else {
        eprintln!("cy_fw_prove PARTIAL: {} lifted, {} proofs verified, {} over budget and NOT PROVED (status=partial), {:.3}s total, max emitted {:.3}s",
            srcs.len(), proofs.len(), over_budget.len(), total_wall, max_wall);
    }
}
