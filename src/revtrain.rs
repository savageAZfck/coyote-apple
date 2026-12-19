//! `coyote-apple revtrain <file.cy> [--steps N] [--fn name] [--json]`
//!
//! Reversible training, proved. A `rev fn` / `rev host fn` is a
//! bijection on the model state for a fixed context (the gradient);
//! its derived inverse is the un-training step. Running the trainer
//! forward N times and the inverse backward over the stored context
//! tape must recover every intermediate model exactly —
//! `inv^N ∘ f^N = id`.
//!
//! This is exact unlearning as a language operation: the training run
//! is invertible, so the pre-training weights are recoverable from the
//! final weights plus the gradient tape, with no checkpoint. The tape
//! is one context tuple per step, not a copy of the model. On the
//! tensor stratum the same inverse is the activation-recompute
//! primitive: a reversible layer's output determines its input, so a
//! training stack can recompute rather than store.
//!
//! `certify` binds the same proof as the `reversible_training` claim;
//! `rev_emit` lowers the host step itself to a garbage-free netlist.

use serde_json::{json, Value};
use std::path::Path;

use coyote::ast::Program;
use coyote::typeck::Checked;
use coyote::vm::Vm;

/// run one chain per reversible trainer, or every `rev` pair when
/// `only` is None. Returns (all recovered, per-chain rows).
pub(crate) fn prove(
    ast: &Program,
    ck: &Checked,
    steps: usize,
    only: Option<&str>,
) -> Result<(bool, Vec<Value>), String> {
    let mut rows: Vec<Value> = Vec::new();
    let mut held = true;

    // tensor stratum — reversible layers / optimizer steps
    for (i, (fwd, inv)) in crate::revcheck::rev_pairs(ast).iter().enumerate() {
        if let Some(name) = only {
            if fwd != name {
                continue;
            }
        }
        let (Some(f), Some(v)) = (
            ck.ane.iter().find(|(n, _)| n == fwd),
            ck.ane.iter().find(|(n, _)| n == inv),
        ) else {
            held = false;
            rows.push(json!({
                "stratum": "tensor",
                "forward": fwd,
                "inverse": inv,
                "steps": steps,
                "held": false,
                "error": "inverse program missing",
            }));
            continue;
        };
        match crate::revcheck::tensor_chain(&f.1, &v.1, fwd, inv, steps, i * 31 + 7) {
            Ok(p) => {
                held &= p.recovered;
                rows.push(json!({
                    "stratum": "tensor",
                    "forward": p.fwd,
                    "inverse": p.inv,
                    "steps": p.steps,
                    "ctx_per_step": p.ctx_per_step,
                    "tape_values": p.steps * p.ctx_per_step,
                    "max_diff": p.max_diff,
                    "held": p.recovered,
                }));
            }
            Err(e) => {
                held = false;
                rows.push(json!({
                    "stratum": "tensor",
                    "forward": fwd,
                    "inverse": inv,
                    "steps": steps,
                    "held": false,
                    "error": e,
                }));
            }
        }
    }

    // host stratum — reversible optimizer steps
    let mut hpairs = crate::revcheck::host_rev_pairs(ast);
    if let Some(name) = only {
        hpairs.retain(|(f, _)| f == name);
    }
    if !hpairs.is_empty() {
        let Some(host) = &ck.host else {
            return Err("`rev host fn` present but no host program compiled".into());
        };
        let fns: Vec<(String, coyote::hostck::HFnT)> =
            host.fns.iter().map(|f| (f.name.clone(), f.clone())).collect();
        let mut vm = Vm::new(host, Vec::new(), "revtrain").map_err(|e| e)?;
        for (i, (fwd, inv)) in hpairs.iter().enumerate() {
            match crate::revcheck::host_chain(
                &mut vm,
                &fns,
                &host.structs,
                fwd,
                inv,
                steps,
                i * 31 + 7,
            ) {
                Ok(p) => {
                    held &= p.recovered;
                    rows.push(json!({
                        "stratum": "host",
                        "forward": p.fwd,
                        "inverse": p.inv,
                        "steps": p.steps,
                        "ctx_per_step": p.ctx_per_step,
                        "tape_values": p.steps * p.ctx_per_step,
                        "max_diff": p.max_diff,
                        "held": p.recovered,
                    }));
                }
                Err(e) => {
                    held = false;
                    rows.push(json!({
                        "stratum": "host",
                        "forward": fwd,
                        "inverse": inv,
                        "steps": steps,
                        "held": false,
                        "error": e,
                    }));
                }
            }
        }
    }

    if let Some(name) = only {
        if rows.is_empty() {
            return Err(format!(
                "`{name}` is not a `rev` pair — revtrain needs a `rev fn` or `rev host fn`"
            ));
        }
    }
    Ok((held, rows))
}

/// `certify` uses this to add the reversible-training claim.
pub(crate) fn claim(ast: &Program, ck: &Checked, steps: usize) -> Result<(bool, Value), String> {
    let (held, chains) = prove(ast, ck, steps, None)?;
    let vacuous = chains.is_empty();
    Ok((
        held,
        json!({
            "held": held,
            "steps": steps,
            "chains": chains,
            "note": if vacuous {
                "vacuous — no `rev` pair"
            } else {
                "inv^N ∘ f^N = id — the training run is a bijection"
            },
        }),
    ))
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!("usage: coyote-apple revtrain <file.cy> [--steps N] [--fn name] [--json]");
        return Err(2);
    };
    let json_out = args.iter().any(|a| a == "--json");
    let steps: usize = args
        .windows(2)
        .find(|w| w[0] == "--steps")
        .and_then(|w| w[1].parse().ok())
        .unwrap_or(8);
    let only = args
        .windows(2)
        .find(|w| w[0] == "--fn")
        .map(|w| w[1].as_str());
    let certify = args
        .windows(2)
        .find(|w| w[0] == "--certify")
        .map(|w| w[1].clone());

    let r = (|| -> Result<(), String> {
        let (_src, ast) =
            coyote::parser::parse_file(Path::new(file)).map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let (held, chains) = prove(&ast, &ck, steps, only)?;
        let (gate_held, gate) = crate::rev_emit::gate_claim_with(&ast, Some(&ck));
        let gates = gate["gates"].as_u64().unwrap_or(0);
        let garbage = gate["erasure"]["garbage_bits"].as_u64().unwrap_or(0);
        let landauer = gate["erasure"]["landauer_floor_joules"]
            .as_f64()
            .unwrap_or(0.0);
        // keep zero printable as `0`, not `-0`
        let landauer = if landauer.abs() < 1e-30 { 0.0 } else { landauer };
        let pass = held && gate_held;
        if pass {
            if let Some(ref cp) = certify {
                let max_diff = chains
                    .iter()
                    .filter_map(|c| c["max_diff"].as_f64())
                    .fold(0.0_f64, f64::max);
                let (proof_held, proof_claim) = crate::gateproof::proof_claim(Path::new(file))
                    .unwrap_or((false, json!({"held": false, "error": "proof binding failed"})));
                let mut cert = json!({
                    "spec": "cyunlearn/0.1",
                    "file": file,
                    "program_sha256": coyote::lower::sha256_hex(_src.as_bytes()),
                    "steps": steps,
                    "chains": chains,
                    "gates": gates,
                    "garbage_bits": garbage,
                    "max_diff": max_diff,
                    "all_bit_exact": max_diff == 0.0 && held,
                    "gate_proof": proof_claim,
                    "all_input_proved": proof_held,
                    "claim": "inv^N o f^N = id — rewound weights equal birth weights bit-for-bit",
                });
                let body = serde_json::to_string(&cert).unwrap();
                let cert_sha = coyote::lower::sha256_hex(body.as_bytes());
                cert["cert_sha256"] = json!(cert_sha);
                let key = std::env::var("COYOTE_CERT_KEY")
                    .unwrap_or_else(|_| "coyote-apple-unlearning-cert-v1".to_string());
                let key_id = if std::env::var_os("COYOTE_CERT_KEY").is_some() {
                    "env:COYOTE_CERT_KEY"
                } else {
                    "builtin-test-key"
                };
                cert["cert_signature"] = json!({
                    "alg": "hmac-sha256",
                    "key_id": key_id,
                    "value": crate::wire::hmac_hex(key.as_bytes(), &cert_sha),
                });
                std::fs::write(cp, serde_json::to_string_pretty(&cert).unwrap())
                    .map_err(|e| format!("{cp}: {e}"))?;
                if !json_out {
                    println!("  ✓ unlearning certificate → {cp} (max_diff {max_diff})");
                }
            }
        }

        if json_out {
            let v = json!({
                "file": file,
                "mode": "revtrain",
                "steps": steps,
                "chains": chains,
                "gates": gates,
                "garbage_bits": garbage,
                "landauer_floor_joules": landauer,
                "verdict": if pass { "pass" } else { "fail" },
            });
            println!("{}", serde_json::to_string(&v).unwrap());
        } else {
            println!("revtrain — {file} ({steps} steps)");
            if chains.is_empty() {
                println!("  (no `rev` trainers)");
            }
            for c in &chains {
                let ok = c["held"].as_bool().unwrap_or(false);
                let stratum = c["stratum"].as_str().unwrap_or("?");
                let fwd = c["forward"].as_str().unwrap_or("?");
                let inv = c["inverse"].as_str().unwrap_or("?");
                if ok {
                    println!(
                        "  ✓ [{stratum}] {fwd} ↔ {inv}   chain {}, tape {} ctx, recovered bit-exact",
                        c["steps"].as_u64().unwrap_or(0),
                        c["tape_values"].as_u64().unwrap_or(0)
                    );
                } else if let Some(e) = c["error"].as_str() {
                    println!("  ✗ [{stratum}] {fwd} ↔ {inv}   {e}");
                } else {
                    println!(
                        "  ✗ [{stratum}] {fwd} ↔ {inv}   max|Δ| {:.6}",
                        c["max_diff"].as_f64().unwrap_or(f64::NAN)
                    );
                }
            }
            println!("  gates {gates}  garbage {garbage} bits  Landauer {landauer:.3e} J");
            println!(
                "{}",
                if pass {
                    "✓ pass — the training run is a bijection; the inverse recovers the initial model"
                } else {
                    "✗ fail — the inverse does not recover the training chain"
                }
            );
        }
        if pass {
            Ok(())
        } else {
            Err("revtrain failed".into())
        }
    })();
    r.map_err(|e| {
        eprintln!("✗ {e}");
        1
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checked(src: &str) -> (Program, Checked) {
        let ast = coyote::parser::parse(src).expect("parse");
        let ck = coyote::typeck::check_all(&ast).expect("typecheck");
        (ast, ck)
    }

    #[test]
    fn host_training_chain_recovers_every_step() {
        let (ast, ck) = checked(
            r#"
            rev host fn sgd_step(st: i64, g: i64) -> i64 {
                var w = st;
                w -= g;
                return w;
            }
            host fn main() -> i64 { return 0; }
            "#,
        );
        let (held, rows) = prove(&ast, &ck, 32, None).unwrap();
        assert!(held, "inv^32 ∘ f^32 must recover the initial model");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["stratum"], "host");
        assert_eq!(rows[0]["steps"], 32);
        assert_eq!(rows[0]["max_diff"], 0.0);
    }

    #[test]
    fn tensor_layer_chain_recovers_every_step() {
        let (ast, ck) = checked(
            r#"
            rev fn residual(st: f16[4], ctx: f16[4]) -> f16[4] {
                var y = st;
                y += ctx;
                y
            }
            host fn main() -> i64 { return 0; }
            "#,
        );
        let (held, rows) = prove(&ast, &ck, 16, None).unwrap();
        assert!(held, "an additive reversible layer must chain");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["stratum"], "tensor");
        assert_eq!(rows[0]["steps"], 16);
    }

    #[test]
    fn no_rev_pair_is_vacuously_true() {
        let (ast, ck) = checked("host fn main() -> i64 { return 0; }");
        let (held, rows) = prove(&ast, &ck, 4, None).unwrap();
        assert!(held);
        assert!(rows.is_empty());
    }

    #[test]
    fn unknown_fn_is_an_error() {
        let (ast, ck) = checked("host fn main() -> i64 { return 0; }");
        assert!(prove(&ast, &ck, 4, Some("nope")).is_err());
    }
}
