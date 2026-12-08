//! `port` — verified legacy code importer.
//!
//! Lifts a deterministic C / fixed-point subset into `.cy` host functions,
//! then refuses to write the result unless a legacy binary oracle agrees
//! bit-for-bit on a deterministic corpus (boundary vectors, seeded fuzz,
//! and an optional exhaustive low-bit slice).
//!
//! The safety posture is taken from the Wicket reference implementation:
//! analyse, lift, then a hard compile/oracle gate before anything is
//! written. A failed lift leaves the destination untouched.
//!
//! ```text
//! legacy.c ──parse──► C AST ──lift──► .cy source ──typecheck──► VM
//!      │                                                    ║
//!      └──────────── legacy binary oracle ────────► max|Δ| == 0
//! ```
//!
//! Only the documented subset is accepted. Anything outside it is a
//! diagnostic, not a silent approximation.

pub mod c_lifter;
pub mod oracle_verify;

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub use c_lifter::{lift, parse_c, LiftOptions};

fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(|s| s.as_str())
}

fn has(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

/// `@port` payload embedded in a generated `.cy` file.
#[derive(Clone, Debug)]
pub struct PortMeta {
    pub source: String,
    pub oracle: String,
    pub bits: usize,
    pub cases: usize,
    pub reversible: bool,
    pub funcs: Vec<String>,
    pub src_sha256: String,
    pub oracle_sha256: String,
}

impl PortMeta {
    pub fn to_json(&self) -> Value {
        json!({
            "source": self.source,
            "oracle": self.oracle,
            "bits": self.bits,
            "cases": self.cases,
            "reversible": self.reversible,
            "funcs": self.funcs,
            "src_sha256": self.src_sha256,
            "oracle_sha256": self.oracle_sha256,
        })
    }

    pub fn directive(&self) -> String {
        format!("// @port {}", serde_json::to_string(&self.to_json()).unwrap())
    }

    pub fn parse(src: &str) -> Result<Option<PortMeta>, String> {
        for line in src.lines() {
            let Some(rest) = line.trim_start().strip_prefix("//") else {
                continue;
            };
            let Some(rest) = rest.trim_start().strip_prefix("@port") else {
                continue;
            };
            let rest = rest.trim();
            if rest.is_empty() {
                return Err("empty @port directive".into());
            }
            let v: Value = serde_json::from_str(rest)
                .map_err(|e| format!("malformed @port directive: {e}"))?;
            let s = |k: &str| -> Result<String, String> {
                v[k].as_str()
                    .map(|x| x.to_string())
                    .ok_or_else(|| format!("@port is missing `{k}`"))
            };
            let funcs: Vec<String> = v["funcs"]
                .as_array()
                .ok_or("@port is missing `funcs`")?
                .iter()
                .filter_map(|f| f.as_str().map(|x| x.to_string()))
                .collect();
            return Ok(Some(PortMeta {
                source: s("source")?,
                oracle: s("oracle")?,
                bits: v["bits"].as_u64().unwrap_or(0) as usize,
                cases: v["cases"].as_u64().unwrap_or(64) as usize,
                reversible: v["reversible"].as_bool().unwrap_or(false),
                funcs,
                src_sha256: s("src_sha256")?,
                oracle_sha256: s("oracle_sha256")?,
            }));
        }
        Ok(None)
    }
}

fn resolve(base: &Path, p: &str) -> PathBuf {
    let pb = PathBuf::from(p);
    if pb.is_absolute() {
        pb
    } else {
        let from_cwd = pb.clone();
        if from_cwd.exists() {
            from_cwd
        } else {
            base.join(p)
        }
    }
}

fn sha_file(p: &Path) -> Result<String, String> {
    let b = std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(coyote::lower::sha256_hex(&b))
}

/// `port` verb.
pub fn run(args: &[String]) -> Result<(), i32> {
    let file = match args.first() {
        Some(f) if !f.starts_with('-') => PathBuf::from(f),
        _ => {
            eprintln!(
                "usage: coyote-apple port <legacy.c> --oracle <legacy_bin> -o <out.cy> \
                 [--cert <out.cycert>] [--bits K] [--cases N] [--reversible] [--json]"
            );
            return Err(2);
        }
    };
    let Some(oracle) = flag(args, "--oracle").map(PathBuf::from) else {
        eprintln!("✗ port: --oracle <legacy_bin> is required — no oracle, no proof");
        return Err(2);
    };
    let Some(out) = flag(args, "-o").map(PathBuf::from) else {
        eprintln!("✗ port: -o <out.cy> is required");
        return Err(2);
    };
    let bits = flag(args, "--bits")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    if bits > 64 {
        eprintln!("✗ --bits must be in 0..=64");
        return Err(2);
    }
    let cases = flag(args, "--cases")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(64);
    if cases > 1_000_000 {
        eprintln!("✗ --cases must be <= 1000000 (a corpus, not a hang)");
        return Err(2);
    }
    let reversible = has(args, "--reversible");
    let json_out = has(args, "--json");
    let cert = flag(args, "--cert").map(PathBuf::from);

    let report = (|| -> Result<Value, String> {
        let src = std::fs::read_to_string(&file)
            .map_err(|e| format!("{}: {e}", file.display()))?;
        let src_sha = coyote::lower::sha256_hex(src.as_bytes());
        let oracle_sha = sha_file(&oracle)?;
        let prog = parse_c(&src)?;
        let opts = LiftOptions { reversible };
        let lifted = lift(&prog, &src, &file.display().to_string(), &opts)?;

        // The port directory is the output's parent; paths in the
        // directive are stored as given so a certificate is portable
        // with the tree it names.
        let mut meta = PortMeta {
            source: file.display().to_string(),
            oracle: oracle.display().to_string(),
            bits,
            cases,
            reversible,
            funcs: lifted.funcs.iter().map(|f| f.name.clone()).collect(),
            src_sha256: src_sha.clone(),
            oracle_sha256: oracle_sha.clone(),
        };
        let cy = lifted.render(&meta);
        if let Some(p) = std::env::var_os("CYO_PORT_DEBUG") {
            let _ = std::fs::write(&p, &cy);
        }

        // Hard gate 1: the lifted source must compile and typecheck.
        let ast = coyote::parser::parse(&cy)
            .map_err(|d| format!("lifted .cy does not parse: {d}"))?;
        let ck = coyote::typeck::check_all(&ast)
            .map_err(|d| format!("lifted .cy does not typecheck: {d}"))?;

        // Hard gate 2: every lifted function must agree with the binary.
        let host = ck
            .host
            .as_ref()
            .ok_or_else(|| "lifted .cy has no host stratum".to_string())?;
        let mut vm = coyote::vm::Vm::new(host, Vec::new(), "port")
            .map_err(|e| format!("port VM: {e}"))?;
        let mut rows = Vec::new();
        let mut all_held = true;
        for lf in &lifted.funcs {
            let cf = prog
                .funcs
                .iter()
                .find(|f| f.name == lf.name)
                .ok_or_else(|| format!("internal: lost C function `{}`", lf.name))?;
            let mut r = oracle_verify::verify_function(
                host, &mut vm, cf, &lifted, &lf.name, &oracle, bits, cases,
            )?;
            r["mode"] = serde_json::json!(match lf.mode {
                crate::port::c_lifter::FnMode::Rev => "rev",
                crate::port::c_lifter::FnMode::Host => "host",
            });
            r["signature"] = serde_json::json!({
                "params": lf.params.iter().map(|p| serde_json::json!({
                    "type": p.ty.show(),
                    "line": p.line,
                })).collect::<Vec<_>>(),
                "ret": lf.ret.show(),
            });
            all_held &= r["held"].as_bool().unwrap_or(false);
            rows.push(r);
        }
        if !all_held {
            let first = rows
                .iter()
                .find(|r| !r["held"].as_bool().unwrap_or(false))
                .unwrap();
            let case = first["counterexample"]
                .as_str()
                .unwrap_or("(see report)");
            let bis = first["bisection"]
                .as_str()
                .map(|s| format!("\n  bisected to: {s}"))
                .unwrap_or_default();
            return Err(format!(
                "oracle disagreed with the lifted program — nothing written\n  {}{}",
                case, bis
            ));
        }

        // Hard gate 3: the contracts the port emits must hold before the
        // file is allowed to exist.
        let (xlate_held, xlate) = crate::xlate::claim(&cy, &ast, &ck)
            .map_err(|e| format!("xlate: {e}"))?;
        let (flow_held, flow) = crate::flow::check_source(&cy, &ast)
            .map_err(|e| format!("flow: {e}"))?;
        let (therm_held, therm) = crate::therm::check_source(&cy, &ast)
            .map_err(|e| format!("therm: {e}"))?;
        let (gate_held, gate) = crate::rev_emit::gate_claim(&ast);
        if !xlate_held || !flow_held || (reversible && (!therm_held || !gate_held)) {
            return Err(format!(
                "self-check failed before write — nothing written\n  xlate={} flow={} therm={} gate={}",
                xlate_held, flow_held, therm_held, gate_held
            ));
        }

        // Safe write: temp in the destination directory, then rename.
        let parent = out.parent().unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let tmp = parent.join(format!(
            ".{}.tmp-{}",
            out.file_name().and_then(|s| s.to_str()).unwrap_or("out.cy"),
            std::process::id()
        ));
        std::fs::write(&tmp, &cy).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &out).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.to_string()
        })?;

        // The directive records the output path too, now that it exists.
        meta.source = file.display().to_string();
        let _ = &meta;

        let mut report = json!({
            "spec": "cyport/0.1",
            "source": file.display().to_string(),
            "source_sha256": src_sha,
            "oracle": oracle.display().to_string(),
            "oracle_sha256": oracle_sha,
            "output": out.display().to_string(),
            "output_sha256": coyote::lower::sha256_hex(cy.as_bytes()),
            "reversible": reversible,
            "bits": bits,
            "cases": rows.iter().map(|r| r["cases"].as_u64().unwrap_or(0)).sum::<u64>(),
            "max_abs_delta": rows.iter().map(|r| r["max_abs_delta"].as_u64().unwrap_or(0)).max().unwrap_or(0),
            "functions": rows,
            "xlate": xlate,
            "flow": flow,
            "thermodynamic_budget": therm,
            "gate_reversible": gate,
            "held": true,
            "note": "the legacy binary and the lifted host program agree bit-for-bit on every checked case",
        });
        report["output_sha256"] = json!(coyote::lower::sha256_hex(cy.as_bytes()));

        if let Some(cert_path) = &cert {
            // Certify the written file. `certify` re-runs every claim,
            // including legacy_port, so a failed oracle cannot leave a
            // certificate behind.
            if let Err(e) = crate::certify::certify_quiet(&out, Some(cert_path)) {
                let _ = std::fs::remove_file(cert_path);
                return Err(format!("certification failed: {e}"));
            }
            report["certificate"] = json!(cert_path.display().to_string());
        }
        Ok(report)
    })();

    match report {
        Ok(r) => {
            if json_out {
                println!("{}", serde_json::to_string_pretty(&r).unwrap());
            } else {
                println!("port — {}", file.display());
                for f in r["functions"].as_array().into_iter().flatten() {
                    let ok = f["held"].as_bool().unwrap_or(false);
                    println!(
                        "  {} {} · {} cases · max|Δ| = {}{}",
                        if ok { "✓" } else { "✗" },
                        f["name"].as_str().unwrap_or("?"),
                        f["cases"],
                        f["max_abs_delta"],
                        if f["bounded_bits"].as_u64().unwrap_or(0) > 0 {
                            format!(" · bounded {}-bit exhaustive", f["bounded_bits"])
                        } else {
                            String::new()
                        }
                    );
                    if f["mode"] == "rev" {
                        println!("      ↳ lowered to `rev host fn`; the inverse is derived and proved");
                    }
                }
                println!(
                    "✓ wrote {} ({} bytes) — oracle parity max|Δ| = 0",
                    r["output"].as_str().unwrap_or("?"),
                    std::fs::metadata(r["output"].as_str().unwrap_or(""))
                        .map(|m| m.len())
                        .unwrap_or(0)
                );
                if let Some(c) = r["certificate"].as_str() {
                    println!("✓ certificate → {c}");
                }
            }
            Ok(())
        }
        Err(e) => {
            eprintln!("✗ {e}");
            Err(1)
        }
    }
}

/// `legacy_port` claim for `certify`.
///
/// Re-hashes the legacy source, the oracle binary and the generated
/// `.cy`, then re-runs the oracle against the VM on the same
/// deterministic corpus. No directive is a vacuous pass.
pub fn claim(
    src: &str,
    ast: &coyote::ast::Program,
    ck: &coyote::typeck::Checked,
    base: &Path,
) -> Result<(bool, Value), String> {
    let Some(meta) = PortMeta::parse(src)? else {
        return Ok((true, json!({"held": true, "note": "no @port declared"})));
    };
    let out_sha = coyote::lower::sha256_hex(src.as_bytes());
    let src_path = resolve(base, &meta.source);
    let oracle_path = resolve(base, &meta.oracle);
    let src_sha = sha_file(&src_path).map_err(|e| format!("legacy source: {e}"))?;
    let oracle_sha = sha_file(&oracle_path).map_err(|e| format!("legacy oracle: {e}"))?;

    let mut violations = Vec::new();
    if src_sha != meta.src_sha256 {
        violations.push(json!({
            "kind": "source_changed",
            "detail": "the legacy C source changed after the port — re-run `coyote-apple port`",
        }));
    }
    if oracle_sha != meta.oracle_sha256 {
        violations.push(json!({
            "kind": "oracle_changed",
            "detail": "the legacy binary changed after the port — its parity proof no longer applies",
        }));
    }

    let host = ck
        .host
        .as_ref()
        .ok_or_else(|| "the ported file has no host stratum".to_string())?;
    let prog = parse_c(
        &std::fs::read_to_string(&src_path).map_err(|e| format!("{}: {e}", src_path.display()))?,
    )?;
    let lifted = lift(
        &prog,
        src,
        &src_path.display().to_string(),
        &LiftOptions {
            reversible: meta.reversible,
        },
    )?;
    let mut vm = coyote::vm::Vm::new(host, Vec::new(), "legacy_port")
        .map_err(|e| format!("port VM: {e}"))?;
    let mut rows = Vec::new();
    let mut parity = true;
    for name in &meta.funcs {
        let Some(cf) = prog.funcs.iter().find(|f| &f.name == name) else {
            violations.push(json!({"kind": "fn_missing", "function": name}));
            parity = false;
            continue;
        };
        match oracle_verify::verify_function(
            host,
            &mut vm,
            cf,
            &lifted,
            name,
            &oracle_path,
            meta.bits,
            meta.cases,
        ) {
            Ok(r) => {
                parity &= r["held"].as_bool().unwrap_or(false);
                rows.push(r);
            }
            Err(e) => {
                parity = false;
                violations.push(json!({"kind": "oracle_error", "function": name, "detail": e}));
            }
        }
    }

    let (xlate_held, xlate) = crate::xlate::claim(src, ast, ck)?;
    let (flow_held, flow) = crate::flow::check_source(src, ast)?;
    let (therm_held, therm) = crate::therm::check_source(src, ast)?;
    let (gate_held, gate) = crate::rev_emit::gate_claim(ast);

    let reversible_ok = !meta.reversible || (therm_held && gate_held);
    let held = violations.is_empty() && parity && xlate_held && flow_held && reversible_ok;
    Ok((
        held,
        json!({
            "spec": "cyport/0.1",
            "held": held,
            "source": src_path.display().to_string(),
            "source_sha256": src_sha,
            "oracle": oracle_path.display().to_string(),
            "oracle_sha256": oracle_sha,
            "output_sha256": out_sha,
            "reversible": meta.reversible,
            "bits": meta.bits,
            "cases": meta.cases,
            "max_abs_delta": rows.iter().map(|r| r["max_abs_delta"].as_u64().unwrap_or(0)).max().unwrap_or(0),
            "functions": rows,
            "xlate": {"held": xlate_held, "claim": xlate},
            "flow": {"held": flow_held, "claim": flow},
            "thermodynamic_budget": {"held": therm_held, "claim": therm},
            "gate_reversible": {"held": gate_held, "claim": gate},
            "violations": violations,
            "note": if held {
                "the legacy binary and the ported program agree bit-for-bit; the contracts are re-derivable offline"
            } else {
                "the legacy port is not proved — a hash, oracle parity, translation, flow, or budget fact failed"
            },
        }),
    ))
}
