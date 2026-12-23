//! `coyote-apple certify <file.cy> [-o cert.json]`
//!
//! Proof-carrying programs — Necula's proof-carrying code realized for
//! neural silicon. A `.cy` program certifies as a bundle of machine-
//! checkable claims:
//!
//!   compiles      — parse + typecheck passed (the checker's own receipt)
//!   parity        — the organism's observable behavior (host return +
//!                   witness chain) is identical on silicon and the CPU
//!                   reference evaluator
//!   referee       — the committed witness chains of both backends
//!   determinism   — two independent device executions produce identical
//!                   committed chains (replay determinism, proven not
//!                   asserted)
//!
//! `certify --check cert.json` re-derives every claim against the
//! source and reports each as held or broken — the third-party check
//! the PCC literature calls verification condition generation.

use coyote::lower::sha256_hex;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn run_backend(file: &Path, dir: &Path, cpu: bool) -> Result<(Vec<String>, String), String> {
    let _ = std::fs::remove_dir_all(dir);
    let mut vm = coyote::load_vm(file, dir, cpu, false, true)?;
    crate::peer::bind_all(&mut vm);
    crate::plugins::bind_all(&mut vm, None);
    let r = vm.run_main()?;
    let ret = vm.stringify(&r);
    let trace = vm
        .witness_log()
        .iter()
        .map(|e| format!("{}:{}", e.tag, e.val))
        .collect();
    Ok((trace, ret))
}

fn commitment(tr: &[String]) -> String {
    let mut acc = String::from("cycert-v1");
    for (i, b) in tr.iter().enumerate() {
        acc = sha256_hex(format!("{acc}|{i}|{b}").as_bytes());
    }
    acc
}

#[allow(dead_code)]
pub(crate) fn certify(file: &Path, out: Option<&Path>) -> Result<(), String> {
    certify_impl(file, out, false, false)
}

/// Same proof, no stdout chatter. `port --json` needs machine-readable
/// output and still wants the certificate written.
pub(crate) fn certify_quiet(file: &Path, out: Option<&Path>) -> Result<(), String> {
    certify_impl(file, out, true, false)
}

/// Capabilities that let a program reach outside the proof sandbox.
/// Certification *executes* the program — three times for `certify` and
/// twice more for `--check` — so an effectful program is a confused
/// deputy: a file that merely claims to be certified can rewrite the
/// host. These are refused unless the caller explicitly opts in.
const EFFECTFUL_CAPS: &[&str] = &["fs", "mesh", "pcc", "cortex", "dissect", "secrets"];

fn declared_caps(ck: &coyote::typeck::Checked) -> Vec<String> {
    let mut caps = ck.caps.clone();
    if let Some(h) = &ck.host {
        for f in &h.fns {
            caps.extend(f.caps.iter().cloned());
        }
    }
    caps.sort();
    caps.dedup();
    caps
}

fn guard_effects(ck: &coyote::typeck::Checked, allow_effects: bool) -> Result<(), String> {
    if allow_effects {
        return Ok(());
    }
    let caps = declared_caps(ck);
    let hit: Vec<&str> = caps
        .iter()
        .filter(|c| EFFECTFUL_CAPS.contains(&c.as_str()))
        .map(|s| s.as_str())
        .collect();
    if hit.is_empty() {
        return Ok(());
    }
    Err(format!(
        "refusing to certify a program that declares effectful caps ({}). \
         Certification executes the program, and it must not touch the host. \
         Re-run with --allow-effects if you accept those side effects.",
        hit.join(", ")
    ))
}

fn certify_impl(
    file: &Path,
    out: Option<&Path>,
    quiet: bool,
    allow_effects: bool,
) -> Result<(), String> {
    let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let src_sha = sha256_hex(src.as_bytes());

    // claim 1: compiles — parse + typecheck is the first proof obligation.
    // The checked AST/program table is kept: the reversible claim
    // re-derives inverse roundtrips from it.
    let checked = coyote::parser::parse_file(file)
        .map_err(|d| d.to_string())
        .and_then(|(_s, ast)| {
            coyote::typeck::check_all(&ast)
                .map(|ck| (ast, ck))
                .map_err(|d| d.to_string())
        });
    let (ast, ck) = match checked {
        Ok(x) => x,
        Err(e) => {
            let v = json!({
                "spec": "cycert/0.1",
                "program": file.display().to_string(),
                "claims": {"compiles": {"held": false, "error": e}},
                "verdict": "BROKEN",
            });
            println!("{}", serde_json::to_string_pretty(&v).unwrap());
            return Err("does not compile".into());
        }
    };

    guard_effects(&ck, allow_effects)?;

    // claims 2-4: dual-backend execution + replay determinism.
    let tmp = std::env::temp_dir().join(format!("cycert-{}", std::process::id()));
    let (dev_trace, dev_ret) = run_backend(file, &tmp.join("dev"), false)?;
    let (cpu_trace, cpu_ret) = run_backend(file, &tmp.join("cpu"), true)?;
    let (dev2_trace, _) = run_backend(file, &tmp.join("dev2"), false)?;

    let (c_dev, c_cpu, c_dev2) = (
        commitment(&dev_trace),
        commitment(&cpu_trace),
        commitment(&dev2_trace),
    );
    let parity = dev_ret == cpu_ret && dev_trace == cpu_trace;
    let replay = c_dev == c_dev2;

    // claim 5: reversible — every `rev fn`'s inverse actually inverts
    // on the reference engine (inv∘f = id, measured not asserted).
    // Vacuously held for programs with no rev fns.
    let mut rev_held = true;
    let mut rev_map = serde_json::Map::new();
    for (i, (fname, iname)) in crate::revcheck::rev_pairs(&ast).iter().enumerate() {
        let key = format!("{fname}↔{iname}");
        let pair = ck
            .ane
            .iter()
            .find(|(n, _)| n == fname)
            .zip(ck.ane.iter().find(|(n, _)| n == iname));
        match pair {
            Some(((_, f), (_, v))) => match crate::revcheck::roundtrip(f, v, i * 31 + 7) {
                Ok((d, _, _)) => {
                    rev_held &= d <= 0.0;
                    rev_map.insert(key, json!({"max_diff": d, "held": d <= 0.0}));
                }
                Err(e) => {
                    rev_held = false;
                    rev_map.insert(key, json!({"held": false, "error": e}));
                }
            },
            None => {
                rev_held = false;
                rev_map.insert(key, json!({"held": false, "error": "inverse program missing"}));
            }
        }
    }
    // host stratum pairs — verified through the VM, exact match.
    let hpairs = crate::revcheck::host_rev_pairs(&ast);
    if let Some(host) = &ck.host {
        match crate::revcheck::host_pairs_check(host, &hpairs) {
            Ok(rows) => {
                for (n, d, p) in rows {
                    rev_held &= p;
                    rev_map.insert(n, json!({"max_diff": d, "held": p}));
                }
            }
            Err(e) => {
                rev_held = false;
                rev_map.insert(
                    "host".to_string(),
                    json!({"held": false, "error": e}),
                );
            }
        }
    } else if !hpairs.is_empty() {
        rev_held = false;
        rev_map.insert(
            "host".to_string(),
            json!({"held": false, "error": "rev host fn present, no host program"}),
        );
    }

    // claim 6: gate_reversible — the same rev host functions lowered to
    // NOT/CNOT/Toffoli and roundtripped at the gate level. This is the
    // `rev_emit` rung: the inverse is the reverse gate list, and the
    // certificate binds the netlist hash, not just a boolean.
    let (gate_held, gate_claim) = crate::rev_emit::gate_claim_with(&ast, Some(&ck));

    // claim 7: thermodynamic_budget — the source's `// @budget`
    // directives checked against the measured netlist. No directives
    // is a vacuous pass (the measurement is still recorded).
    let (therm_held, therm_claim) = crate::therm::check_source(&src, &ast).unwrap_or((
        false,
        json!({"held": false, "error": "thermodynamic budget check failed"}),
    ));

    // claim 8: noninterference — no secret internal reaches an
    // observable channel without an audited `@declassify`. Implicit
    // flows (secret-conditioned branches) are included.
    let (flow_held, flow_claim) = crate::flow::check_source(&src, &ast).unwrap_or((
        false,
        json!({"held": false, "error": "noninterference check failed"}),
    ));

    // claim 9: differential_privacy — the serving schedule's calibrated
    // mechanisms composed under sequential/advanced composition must fit
    // the declared budget. No @dp at all is a vacuous pass.
    let (dp_held, dp_claim) = crate::dp::check_source(&src, &ast).unwrap_or((
        false,
        json!({"held": false, "error": "differential privacy check failed"}),
    ));

    // claim 10: session_types — if the program carries a
    // `// @session <global.mps> [trace=...]` directive, validate and
    // project the quoted global type and replay the fleet trace. No
    // directive is a vacuous pass.
    let base = file.parent().unwrap_or_else(|| Path::new("."));
    let (sess_held, sess_claim) = crate::session::check_directives(&src, base).unwrap_or((
        false,
        json!({"held": false, "error": "session type check failed"}),
    ));

    // claim 11: encrypted_reversible — for each `// @enc rev NAME`,
    // garble the lowered netlist and check that forward decodes to the
    // plaintext result and backward recovers the initial labels. No
    // directive is a vacuous pass.
    let (enc_held, enc_claim) = crate::enc_rev::claim(&src, &ast).unwrap_or((
        false,
        json!({"held": false, "error": "encrypted reversible claim failed"}),
    ));

    // claim 12: model_artifact — scan the directory named by
    // `// @model <dir>`, hash every file and safetensors tensor, check
    // layer-shard totality, and verify that each `param @ "file::tensor"`
    // resolves to a compatible tensor. No directive is a vacuous pass.
    let (model_held, model_claim) = crate::modelproof::claim(&src, &ast, base).unwrap_or((
        false,
        json!({"held": false, "error": "model artifact proof failed"}),
    ));

    // claim 13: translation_validation — for every `// @xlate NAME`,
    // compare the bit-level rev netlist against the VM's word semantics
    // on a deterministic corpus with boundary coverage. No directive is
    // a vacuous pass.
    let (xlate_held, xlate_claim) = crate::xlate::claim(&src, &ast, &ck).unwrap_or((
        false,
        json!({"held": false, "error": "translation validation failed"}),
    ));

    // claim 14: lineage_carrying — for every `// @lineage fn NAME`,
    // propagate per-value provenance through tensors and host arithmetic
    // and check the declared allow/deny contracts. No directive is a
    // vacuous pass.
    let (lineage_held, lineage_claim) = crate::lineage::claim(&src, &ast, &ck).unwrap_or((
        false,
        json!({"held": false, "error": "lineage contract check failed"}),
    ));

    // claim 14b: gate_proof — bind the all-input RUP proof digest for
    // every supported rev host function.
    let (proof_held, proof_claim) = crate::gateproof::proof_claim(file).unwrap_or((
        false,
        json!({"held": false, "error": "all-input proof binding failed"}),
    ));

    // claim 14c: cross_substrate — proof-carrying receipts comparing the
    // canonical matmul and attention references with the three simulated
    // substrates under a fixed tolerance.
    let (sub_m_held, sub_m) = crate::xlate::substrate_claim("matmul", 0.05);
    let (sub_a_held, sub_a) = crate::xlate::substrate_claim("attention", 0.05);
    let sub_held = sub_m_held && sub_a_held;
    let sub_claim = json!({
        "held": sub_held,
        "receipts": {"matmul": sub_m, "attention": sub_a},
    });

    // claim 15: reversible_training — run every `rev host fn` trainer
    // forward 8 steps, then its derived inverse backward over the
    // stored context tape, and demand every intermediate model returns
    // bit-exact. Exact unlearning, proved not asserted.
    let (train_held, train_claim) = crate::revtrain::claim(&ast, &ck, 8).unwrap_or((
        false,
        json!({"held": false, "error": "reversible-training proof failed"}),
    ));

    // claim 16: legacy_port — if the source carries a `// @port` directive,
    // re-hash the legacy C source, the oracle binary and this `.cy`, then
    // re-run the oracle parity corpus. No directive is a vacuous pass.
    let (legacy_held, legacy_claim) =
        crate::port::claim(&src, &ast, &ck, base).unwrap_or((
            false,
            json!({"held": false, "error": "legacy port re-derivation failed"}),
        ));

    let mut claims = json!({
        "compiles": {"held": true},
        "parity": {
            "held": parity,
            "silicon_return": dev_ret, "cpu_return": cpu_ret,
            "silicon_witness": dev_trace.len(), "cpu_witness": cpu_trace.len(),
        },
        "commitments": {"silicon": c_dev, "cpu_reference": c_cpu, "silicon_replay": c_dev2},
        "replay_determinism": {"held": replay},
        "reversible": {"held": rev_held, "tol": 0.0, "pairs": rev_map},
        "gate_reversible": gate_claim,
        "thermodynamic_budget": therm_claim,
        "noninterference": flow_claim,
        "differential_privacy": dp_claim,
        "session_types": sess_claim,
        "encrypted_reversible": enc_claim,
        "model_artifact": model_claim,
        "translation_validation": xlate_claim,
        "gate_proof": proof_claim,
        "cross_substrate": sub_claim,
        "lineage_carrying": lineage_claim,
        "reversible_training": train_claim,
        "legacy_port": legacy_claim,
    });
    let cert_sha = sha256_hex(serde_json::to_string(&claims).unwrap().as_bytes());
    claims["cert_sha256"] = json!(cert_sha);

    let v = json!({
        "spec": "cycert/0.1",
        "program": file.display().to_string(),
        "program_sha256": src_sha,
        "toolchain": {
            "crate": "coyote-apple",
            "version": env!("CARGO_PKG_VERSION"),
        },
        "built": std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        "claims": claims,
        "verdict": if parity && replay && rev_held && gate_held && therm_held && flow_held && dp_held && sess_held && enc_held && model_held && xlate_held && proof_held && sub_held && lineage_held && train_held && legacy_held { "CERTIFIED" } else { "BROKEN" },
    });
    let s = serde_json::to_string_pretty(&v).unwrap();
    match out {
        Some(p) => {
            std::fs::write(p, &s).map_err(|e| e.to_string())?;
            if !quiet {
                println!("✓ certified → {} ({})", p.display(), &cert_sha[..16]);
                for (k, c) in claims.as_object().unwrap() {
                    if let Some(h) = c["held"].as_bool() {
                        println!("  {k}: {}", if h { "held" } else { "BROKEN" });
                    }
                }
            }
        }
        None => {
            if !quiet {
                println!("{s}");
            }
        }
    }
    if parity && replay && rev_held && gate_held && therm_held && flow_held && dp_held && sess_held && enc_held && model_held && xlate_held && proof_held && sub_held && lineage_held && train_held && legacy_held {
        Ok(())
    } else {
        Err("certificate claims broken".into())
    }
}

fn check(cert_path: &Path, allow_effects: bool) -> Result<(), String> {
    let text = std::fs::read_to_string(cert_path).map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let prog = v["program"].as_str().ok_or("cert missing program")?;
    let file = Path::new(prog);
    let claimed_src = v["program_sha256"].as_str().unwrap_or("");
    let src_now = sha256_hex(&std::fs::read(file).map_err(|e| e.to_string())?);
    if src_now != claimed_src {
        return Err("source changed since certification — certificate void".into());
    }
    // `--check` re-executes the program too, so the same effect guard
    // applies: a certificate is data, but the program it names is code.
    let src_text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let ast = coyote::parser::parse(&src_text).map_err(|d| d.to_string())?;
    let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
    guard_effects(&ck, allow_effects)?;
    let tmp = std::env::temp_dir().join(format!("cycert-check-{}", std::process::id()));
    let (dev_trace, dev_ret) = run_backend(file, &tmp.join("dev"), false)?;
    let (cpu_trace, cpu_ret) = run_backend(file, &tmp.join("cpu"), true)?;
    let (dev2_trace, _) = run_backend(file, &tmp.join("dev2"), false)?;
    let c_dev = commitment(&dev_trace);
    let c_cpu = commitment(&cpu_trace);
    let c_dev2 = commitment(&dev2_trace);
    let claims = &v["claims"];
    let mut ok = true;
    let mut check = |name: &str, held: bool| {
        println!("  {name}: {}", if held { "held" } else { "BROKEN" });
        ok &= held;
    };
    check("source_unchanged", true);
    check(
        "parity",
        dev_ret == cpu_ret
            && dev_trace == cpu_trace
            && c_dev == claims["commitments"]["silicon"].as_str().unwrap_or("")
            && c_cpu
                == claims["commitments"]["cpu_reference"]
                    .as_str()
                    .unwrap_or(""),
    );
    let fresh_replay = c_dev == c_dev2;
    check(
        "replay_determinism",
        fresh_replay
            && claims["replay_determinism"]["held"].as_bool() == Some(fresh_replay)
            && c_dev2
                == claims["commitments"]["silicon_replay"]
                    .as_str()
                    .unwrap_or(""),
    );
    // reversible claim — re-derive every rev pair's roundtrip and
    // compare against what the certificate recorded.
    let rev_ok = (|| -> Result<bool, String> {
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let recorded = &claims["reversible"]["pairs"];
        for (i, (fname, iname)) in crate::revcheck::rev_pairs(&ast).iter().enumerate() {
            let key = format!("{fname}↔{iname}");
            let claimed = recorded
                .get(&key)
                .and_then(|c| c["held"].as_bool())
                .unwrap_or(false);
            let pair = ck
                .ane
                .iter()
                .find(|(n, _)| n == fname)
                .zip(ck.ane.iter().find(|(n, _)| n == iname));
            let held = match pair {
                Some(((_, f), (_, v))) => crate::revcheck::roundtrip(f, v, i * 31 + 7)
                    .map(|(d, _, _)| d <= 0.0)
                    .unwrap_or(false),
                None => false,
            };
            if held != claimed {
                return Ok(false);
            }
        }
        // host pairs — re-derive through the VM and compare held flags.
        let hpairs = crate::revcheck::host_rev_pairs(&ast);
        if let Some(host) = &ck.host {
            for (n, _d, p) in
                crate::revcheck::host_pairs_check(host, &hpairs).unwrap_or_default()
            {
                let claimed = recorded
                    .get(&n)
                    .and_then(|c| c["held"].as_bool())
                    .unwrap_or(false);
                if p != claimed {
                    return Ok(false);
                }
            }
        } else if !hpairs.is_empty() {
            return Ok(false);
        }
        Ok(true)
    })()
    .unwrap_or(false);
    check("reversible", rev_ok);
    // gate_reversible claim — re-derive the netlist and compare the
    // per-function hashes, not just the recorded boolean.
    let gate_ok = (|| -> Result<bool, String> {
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let (held, fresh) = crate::rev_emit::gate_claim_with(&ast, Some(&ck));
        let recorded = &claims["gate_reversible"];
        if recorded["held"].as_bool().unwrap_or(false) != held {
            return Ok(false);
        }
        if !held {
            // the recorded claim itself is broken; re-derivation agrees
            // that it is broken, so the certificate must not verify.
            return Ok(false);
        }
        let rf = recorded["functions"].as_array().cloned().unwrap_or_default();
        let ff = fresh["functions"].as_array().cloned().unwrap_or_default();
        if rf.len() != ff.len() {
            return Ok(false);
        }
        for (a, b) in rf.iter().zip(ff.iter()) {
            if a["name"] != b["name"]
                || a["supported"] != b["supported"]
                || a["verified"] != b["verified"]
                || a["netlist_sha256"].as_str() != b["netlist_sha256"].as_str()
            {
                return Ok(false);
            }
        }
        Ok(true)
    })()
    .unwrap_or(false);
    check("gate_reversible", gate_ok);
    // thermodynamic_budget claim — re-read the directives and compare
    // the recorded measurement.
    let therm_ok = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let (fresh_held, fresh) = crate::therm::check_source(&src, &ast)?;
        let recorded = &claims["thermodynamic_budget"];
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        if recorded["measured"]["garbage_bits"] != fresh["measured"]["garbage_bits"] {
            return Ok(false);
        }
        if recorded["measured"]["gates"] != fresh["measured"]["gates"] {
            return Ok(false);
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("thermodynamic_budget", therm_ok);
    // noninterference claim — re-read the policy and re-derive the
    // violations/releases, then compare with the recorded claim.
    let flow_ok = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let (fresh_held, fresh) = crate::flow::check_source(&src, &ast)?;
        let recorded = &claims["noninterference"];
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        let rv = recorded["violations"].as_array().cloned().unwrap_or_default();
        let fv = fresh["violations"].as_array().cloned().unwrap_or_default();
        if rv.len() != fv.len() {
            return Ok(false);
        }
        let rr = recorded["releases"].as_array().cloned().unwrap_or_default();
        let fr = fresh["releases"].as_array().cloned().unwrap_or_default();
        if rr.len() != fr.len() {
            return Ok(false);
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("noninterference", flow_ok);
    // differential_privacy claim — re-read the directives, re-run the
    // calibration + composition, compare the verdict and composed loss.
    let dp_ok = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let (fresh_held, fresh) = crate::dp::check_source(&src, &ast)?;
        let recorded = &claims["differential_privacy"];
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        if recorded != &fresh {
            return Ok(false);
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("differential_privacy", dp_ok);
    // session_types claim — re-read the `@session` directive, re-run
    // validation/projection/trace, compare verdict and projections.
    let sess_ok = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let base = file.parent().unwrap_or_else(|| Path::new("."));
        let (fresh_held, fresh) = crate::session::check_directives(&src, base)?;
        let recorded = &claims["session_types"];
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        let rp = recorded["projections"].as_array().cloned().unwrap_or_default();
        let fp = fresh["projections"].as_array().cloned().unwrap_or_default();
        if rp.len() != fp.len() {
            return Ok(false);
        }
        for (a, b) in rp.iter().zip(fp.iter()) {
            if a["role"] != b["role"] || a["local"] != b["local"] {
                return Ok(false);
            }
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("session_types", sess_ok);
    // encrypted_reversible claim — re-read `@enc rev`, re-garble and
    // compare the verdict and each function's two facts.
    let enc_ok = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let (fresh_held, fresh) = crate::enc_rev::claim(&src, &ast)?;
        let recorded = &claims["encrypted_reversible"];
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        if recorded != &fresh {
            return Ok(false);
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("encrypted_reversible", enc_ok);
    // model_artifact claim — re-read `@model`, re-scan the artifact tree
    // and compare the root, bindings, and violations.
    let model_ok = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        let base = file.parent().unwrap_or_else(|| Path::new("."));
        let (fresh_held, fresh) = crate::modelproof::claim(&src, &ast, base)?;
        let recorded = &claims["model_artifact"];
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        if recorded["root"] != fresh["root"] {
            return Ok(false);
        }
        if recorded["bindings"] != fresh["bindings"] {
            return Ok(false);
        }
        if recorded["violations"] != fresh["violations"] {
            return Ok(false);
        }
        if recorded["files"].as_array().map(|a| a.len())
            != fresh["files"].as_array().map(|a| a.len())
        {
            return Ok(false);
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("model_artifact", model_ok);
    // translation_validation claim — re-run the VM-vs-netlist check and
    // compare the verdict and each function's corpus facts.
    let xlate_ok = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let (fresh_held, fresh) = crate::xlate::claim(&src, &ast, &ck)?;
        let recorded = &claims["translation_validation"];
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        let rf = recorded["functions"].as_array().cloned().unwrap_or_default();
        let ff = fresh["functions"].as_array().cloned().unwrap_or_default();
        if rf.len() != ff.len() {
            return Ok(false);
        }
        for (a, b) in rf.iter().zip(ff.iter()) {
            if a["name"] != b["name"]
                || a["held"] != b["held"]
                || a["cases"] != b["cases"]
                || a["netlist_sha256"] != b["netlist_sha256"]
                || a["mismatches"].as_array().map(|m| m.len())
                    != b["mismatches"].as_array().map(|m| m.len())
            {
                return Ok(false);
            }
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("translation_validation", xlate_ok);
    // gate_proof claim — re-run the all-input proof for every supported
    // rev host function and compare the stored proof digests, not just
    // the recorded boolean.
    let proof_ok = (|| -> Result<bool, String> {
        let recorded = &claims["gate_proof"];
        let (fresh_held, fresh) = crate::gateproof::proof_claim(file)?;
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        let rf = recorded["functions"].as_array().cloned().unwrap_or_default();
        let ff = fresh["functions"].as_array().cloned().unwrap_or_default();
        if rf.len() != ff.len() {
            return Ok(false);
        }
        for (a, b) in rf.iter().zip(ff.iter()) {
            if a["name"] != b["name"]
                || a["supported"] != b["supported"]
                || a["held"] != b["held"]
                || a["proof_sha256"] != b["proof_sha256"]
                || a["netlist_sha256"] != b["netlist_sha256"]
            {
                return Ok(false);
            }
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("gate_proof", proof_ok);
    // cross_substrate claim — rebuild both receipts and compare every
    // field, including the canonical input/output and receipt digests.
    let sub_ok = (|| -> Result<bool, String> {
        let recorded = &claims["cross_substrate"];
        let (m_held, m) = crate::xlate::substrate_claim("matmul", 0.05);
        let (a_held, a) = crate::xlate::substrate_claim("attention", 0.05);
        let fresh_held = m_held && a_held;
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        if recorded["receipts"]["matmul"]["held"] != m["held"]
            || recorded["receipts"]["attention"]["held"] != a["held"]
            || recorded["receipts"]["matmul"]["hashes"] != m["hashes"]
            || recorded["receipts"]["attention"]["hashes"] != a["hashes"]
            || recorded["receipts"]["matmul"]["cases"] != m["cases"]
            || recorded["receipts"]["attention"]["cases"] != a["cases"]
        {
            return Ok(false);
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("cross_substrate", sub_ok);
    // lineage_carrying claim — re-propagate provenance and compare the
    // root, verdict, and each contract's outcome.
    let lineage_ok = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let (fresh_held, fresh) = crate::lineage::claim(&src, &ast, &ck)?;
        let recorded = &claims["lineage_carrying"];
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        if recorded["root"] != fresh["root"] {
            return Ok(false);
        }
        let rc = recorded["contracts"].as_array().cloned().unwrap_or_default();
        let fc = fresh["contracts"].as_array().cloned().unwrap_or_default();
        if rc.len() != fc.len() {
            return Ok(false);
        }
        for (a, b) in rc.iter().zip(fc.iter()) {
            if a["fn"] != b["fn"]
                || a["kind"] != b["kind"]
                || a["held"] != b["held"]
                || a["violations"].as_array().map(|v| v.len())
                    != b["violations"].as_array().map(|v| v.len())
            {
                return Ok(false);
            }
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("lineage_carrying", lineage_ok);
    // reversible_training claim — re-run the forward/inverse chain and
    // compare the recorded per-trainer result.
    let train_ok = (|| -> Result<bool, String> {
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let recorded = &claims["reversible_training"];
        let (fresh_held, fresh) = crate::revtrain::claim(&ast, &ck, 8)?;
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        let rc = recorded["chains"].as_array().cloned().unwrap_or_default();
        let fc = fresh["chains"].as_array().cloned().unwrap_or_default();
        if rc.len() != fc.len() {
            return Ok(false);
        }
        for (a, b) in rc.iter().zip(fc.iter()) {
            if a["forward"] != b["forward"]
                || a["steps"] != b["steps"]
                || a["held"] != b["held"]
            {
                return Ok(false);
            }
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("reversible_training", train_ok);
    // legacy_port claim — re-hash the legacy source, oracle and output,
    // re-run the oracle parity corpus, and compare the recorded facts.
    let legacy_ok = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let base = file.parent().unwrap_or_else(|| Path::new("."));
        let (fresh_held, fresh) = crate::port::claim(&src, &ast, &ck, base)?;
        let recorded = &claims["legacy_port"];
        if recorded["held"].as_bool().unwrap_or(false) != fresh_held {
            return Ok(false);
        }
        for key in ["source_sha256", "oracle_sha256", "output_sha256"] {
            if recorded[key].as_str() != fresh[key].as_str() {
                return Ok(false);
            }
        }
        if recorded["max_abs_delta"] != fresh["max_abs_delta"] {
            return Ok(false);
        }
        if recorded["bits"] != fresh["bits"] || recorded["cases"] != fresh["cases"] {
            return Ok(false);
        }
        let rf = recorded["functions"].as_array().cloned().unwrap_or_default();
        let ff = fresh["functions"].as_array().cloned().unwrap_or_default();
        if rf.len() != ff.len() {
            return Ok(false);
        }
        for (a, b) in rf.iter().zip(ff.iter()) {
            if a["name"] != b["name"] || a["held"] != b["held"] || a["cases"] != b["cases"] {
                return Ok(false);
            }
        }
        Ok(fresh_held)
    })()
    .unwrap_or(false);
    check("legacy_port", legacy_ok);
    if ok {
        println!("✓ certificate verified — all claims hold");
        Ok(())
    } else {
        Err("certificate claims broken".into())
    }
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(first) = args.first() else {
        eprintln!("usage: coyote-apple certify <file.cy> [-o cert.json] [--allow-effects]");
        eprintln!("       coyote-apple certify --check <cert.json> [--allow-effects]");
        return Err(2);
    };
    let allow_effects = args.iter().any(|a| a == "--allow-effects");
    let r = if first == "--check" {
        args.get(1).map(|p| check(Path::new(p), allow_effects))
    } else {
        let out = args
            .iter()
            .position(|a| a == "-o")
            .and_then(|i| args.get(i + 1))
            .map(PathBuf::from);
        Some(certify_impl(
            Path::new(first),
            out.as_deref(),
            false,
            allow_effects,
        ))
    };
    match r {
        Some(Ok(())) => Ok(()),
        Some(Err(e)) => {
            eprintln!("✗ {e}");
            Err(1)
        }
        None => Err(2),
    }
}
