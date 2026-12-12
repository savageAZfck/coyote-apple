//! therm — the thermodynamic budget checker.
//!
//! `rev_emit` already *measures* the only irreversibility a reversible
//! program has: scratch bits left set at forward exit, and the
//! Landauer floor for erasing them. This module turns that measurement
//! into a **checked contract**:
//!
//! ```cy
//! // @budget garbage_bits 0
//! // @budget landauer_joules 0
//! // @budget temperature_k 300
//! // @budget fn:arx8:garbage_bits 0
//! ```
//!
//! The directives live in the source (a toolchain convention, like
//! `//go:build`), so the contract travels with the program and is
//! visible to review. `coyote-apple therm f.cy` measures the netlist
//! and fails if any declared bound is exceeded. `certify` binds the
//! result as the `thermodynamic_budget` claim, and `certify --check`
//! re-derives it.
//!
//! A budget over a function that cannot be gate-lowered is reported as
//! **unproven**, not as a pass: a bound you cannot measure is not a
//! bound.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

use coyote::ast::Program;

/// Boltzmann constant, J/K — the same value `rev_emit` uses.
const K_B: f64 = 1.380_649e-23;
const DEFAULT_TEMPERATURE_K: f64 = 300.0;

#[derive(Debug, Clone, Default)]
pub struct Budget {
    pub garbage_bits: Option<u64>,
    pub landauer_joules: Option<f64>,
    pub temperature_k: Option<f64>,
    /// function name → garbage-bit ceiling
    pub per_fn: BTreeMap<String, u64>,
}

impl Budget {
    pub fn is_empty(&self) -> bool {
        self.garbage_bits.is_none()
            && self.landauer_joules.is_none()
            && self.temperature_k.is_none()
            && self.per_fn.is_empty()
    }

    pub fn temperature(&self) -> f64 {
        self.temperature_k.unwrap_or(DEFAULT_TEMPERATURE_K)
    }
}

/// Scan source comments for `// @budget <key> <value>`.
///
/// Keys:
///   garbage_bits <u64>
///   landauer_joules <f64>
///   temperature_k <f64>
///   fn:<name>:garbage_bits <u64>
pub fn parse(src: &str) -> Result<Budget, String> {
    let mut b = Budget::default();
    for (i, line) in src.lines().enumerate() {
        let Some(rest) = line.trim_start().strip_prefix("//") else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(rest) = rest.strip_prefix("@budget") else {
            continue;
        };
        let rest = rest.trim();
        if rest.is_empty() {
            continue;
        }
        let mut parts = rest.splitn(2, char::is_whitespace);
        let key = parts.next().unwrap_or("");
        let val = parts.next().unwrap_or("").trim();
        let bad = |what: &str| format!("line {}: @budget {key} {what}", i + 1);
        if let Some(fname) = key
            .strip_prefix("fn:")
            .and_then(|s| s.strip_suffix(":garbage_bits"))
        {
            let n: u64 = val.parse().map_err(|_| bad("needs a non-negative integer"))?;
            b.per_fn.insert(fname.to_string(), n);
            continue;
        }
        match key {
            "garbage_bits" => {
                b.garbage_bits =
                    Some(val.parse().map_err(|_| bad("needs a non-negative integer"))?);
            }
            "landauer_joules" => {
                let j: f64 = val.parse().map_err(|_| bad("needs a number"))?;
                if j < 0.0 || !j.is_finite() {
                    return Err(bad("must be finite and non-negative"));
                }
                b.landauer_joules = Some(j);
            }
            "temperature_k" => {
                let t: f64 = val.parse().map_err(|_| bad("needs a number"))?;
                if !(t.is_finite() && t > 0.0) {
                    return Err(bad("must be a positive Kelvin temperature"));
                }
                b.temperature_k = Some(t);
            }
            other => return Err(bad(&format!("unknown key `{other}`"))),
        }
    }
    Ok(b)
}

fn landauer(bits: u64, t: f64) -> f64 {
    bits as f64 * K_B * t * std::f64::consts::LN_2
}

/// Check a budget against the measured gate claim.
pub fn check(budget: &Budget, measured: &Value) -> (bool, Value) {
    let temperature = budget.temperature();
    let total_garbage = measured["erasure"]["garbage_bits"].as_u64().unwrap_or(0);
    let total_joules = landauer(total_garbage, temperature);
    let gates = measured["gates"].as_u64().unwrap_or(0);
    let unsupported = measured["unsupported"].as_u64().unwrap_or(0);

    let mut violations: Vec<Value> = Vec::new();

    // A declared bound is only meaningful when every rev function was
    // actually lowered. Unsupported bodies are unmeasured, not zero.
    if !budget.is_empty() && unsupported > 0 {
        violations.push(json!({
            "kind": "unmeasured",
            "detail": format!("{unsupported} rev function(s) were not gate-lowered — a budget cannot be proven over them"),
        }));
    }
    if let Some(b) = budget.garbage_bits {
        if total_garbage > b {
            violations.push(json!({
                "kind": "garbage_bits",
                "declared": b,
                "measured": total_garbage,
            }));
        }
    }
    if let Some(b) = budget.landauer_joules {
        // exact comparison against the floor at the declared
        // temperature; epsilon only absorbs floating-point rounding
        if total_joules > b + 1e-30 {
            violations.push(json!({
                "kind": "landauer_joules",
                "declared": b,
                "measured": total_joules,
                "temperature_k": temperature,
            }));
        }
    }
    for (fname, cap) in &budget.per_fn {
        let f = measured["functions"]
            .as_array()
            .and_then(|fs| fs.iter().find(|f| f["name"].as_str() == Some(fname.as_str())));
        match f {
            None => violations.push(json!({
                "kind": "fn_unknown",
                "function": fname,
                "detail": "no such rev function in the measured netlist",
            })),
            Some(f) if !f["supported"].as_bool().unwrap_or(false) => {
                violations.push(json!({
                    "kind": "fn_unmeasured",
                    "function": fname,
                    "detail": "function was not gate-lowered",
                }))
            }
            Some(f) => {
                let got = f["garbage_bits"].as_u64().unwrap_or(0);
                if got > *cap {
                    violations.push(json!({
                        "kind": "fn_garbage_bits",
                        "function": fname,
                        "declared": cap,
                        "measured": got,
                    }));
                }
            }
        }
    }

    let held = violations.is_empty();
    (
        held,
        json!({
            "held": held,
            "declared": {
                "garbage_bits": budget.garbage_bits,
                "landauer_joules": budget.landauer_joules,
                "temperature_k": budget.temperature_k,
                "fn": budget.per_fn,
            },
            "measured": {
                "gates": gates,
                "garbage_bits": total_garbage,
                "landauer_floor_joules_at_declared_temperature": total_joules,
                "unsupported": unsupported,
            },
            "violations": violations,
        }),
    )
}

/// Read a source file, parse its `@budget` directives, measure it, and
/// check. Returns (held, claim). No directives → vacuous pass with the
/// measurement attached.
pub fn check_source(src: &str, ast: &Program) -> Result<(bool, Value), String> {
    let budget = parse(src)?;
    let ck = coyote::typeck::check_all(ast).ok();
    let (gate_held, measured) = crate::rev_emit::gate_claim_with(ast, ck.as_ref());
    if budget.is_empty() {
        // A file with rev fns that lowered to zero gates is not a
        // vacuous pass — it means lowering failed or was unsupported
        // (e.g. tensor-struct state without a checked program).
        let has_rev = ast.decls.iter().any(|d| match d {
            coyote::ast::Decl::Fn(f) => f.v.target == coyote::ast::Target::Rev,
            coyote::ast::Decl::HostFn(f) => f.v.rev,
            _ => false,
        });
        let gates_zero = measured["gates"].as_u64().unwrap_or(0) == 0;
        if has_rev && gates_zero {
            return Ok((
                false,
                json!({
                    "held": false,
                    "note": "rev fns present but zero gates measured — lowering unsupported or failed (see rev_emit)",
                    "gate_measured": gate_held,
                    "measured": {
                        "gates": measured["gates"],
                        "garbage_bits": measured["erasure"]["garbage_bits"],
                        "landauer_floor_joules": measured["erasure"]["landauer_floor_joules"],
                    },
                }),
            ));
        }
        return Ok((
            true,
            json!({
                "held": true,
                "note": "no @budget declared",
                "gate_measured": gate_held,
                "measured": {
                    "gates": measured["gates"],
                    "garbage_bits": measured["erasure"]["garbage_bits"],
                    "landauer_floor_joules": measured["erasure"]["landauer_floor_joules"],
                },
            }),
        ));
    }
    let (held, mut claim) = check(&budget, &measured);
    if !gate_held {
        if let Some(vs) = claim["violations"].as_array_mut() {
            vs.push(json!({
                "kind": "gate_unverified",
                "detail": "the gate-level roundtrip did not verify, so the measured cost is not trustworthy",
            }));
        }
    }
    claim["gate_measured"] = json!(gate_held);
    Ok((held && gate_held, claim))
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!("usage: coyote-apple therm <file.cy> [--json]");
        return Err(2);
    };
    let json_out = args.iter().any(|a| a == "--json");
    let r = (|| -> Result<(), String> {
        let src = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        let (_s, ast) =
            coyote::parser::parse_file(Path::new(file)).map_err(|d| d.to_string())?;
        coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let (held, claim) = check_source(&src, &ast)?;
        if json_out {
            let v = json!({
                "file": file,
                "mode": "therm",
                "claim": claim,
                "verdict": if held { "pass" } else { "fail" },
            });
            println!("{}", serde_json::to_string(&v).unwrap());
        } else {
            let g = claim["measured"]["garbage_bits"]
                .as_u64()
                .unwrap_or(0);
            let j = claim["measured"]["landauer_floor_joules_at_declared_temperature"]
                .as_f64()
                .or_else(|| claim["measured"]["landauer_floor_joules"].as_f64())
                .unwrap_or(0.0);
            let gates = claim["measured"]["gates"].as_u64().unwrap_or(0);
            println!("therm — {file}");
            println!("  gates {gates}  garbage {g} bits  Landauer {j:.3e} J");
            if let Some(n) = claim.get("note").and_then(|n| n.as_str()) {
                println!("  {n}");
            }
            if let Some(vs) = claim["violations"].as_array() {
                for v in vs {
                    println!("  ✗ {v}");
                }
            }
            println!(
                "{}",
                if held {
                    "✓ pass — every declared thermodynamic bound holds"
                } else {
                    "✗ fail — measured cost exceeds the declared budget"
                }
            );
        }
        if held {
            Ok(())
        } else {
            Err("thermodynamic budget violated".into())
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

    fn checked(src: &str) -> (String, Program) {
        let ast = coyote::parser::parse(src).expect("parse");
        coyote::typeck::check_all(&ast).expect("typecheck");
        (src.to_string(), ast)
    }

    #[test]
    fn parses_directives() {
        let b = parse(
            "// @budget garbage_bits 0\n// @budget landauer_joules 0\n// @budget temperature_k 300\n// @budget fn:arx8:garbage_bits 0\n",
        )
        .unwrap();
        assert_eq!(b.garbage_bits, Some(0));
        assert_eq!(b.landauer_joules, Some(0.0));
        assert_eq!(b.temperature(), 300.0);
        assert_eq!(b.per_fn.get("arx8"), Some(&0));
    }

    #[test]
    fn unknown_key_is_an_error() {
        assert!(parse("// @budget entropy 3\n").is_err());
    }

    #[test]
    fn clean_program_meets_zero_budget() {
        let (src, ast) = checked(
            r#"
            // @budget garbage_bits 0
            // @budget landauer_joules 0
            rev host fn step(st: i64, g: i64) -> i64 {
                var w = st;
                w -= g;
                return w;
            }
            host fn main() -> i64 { return 0; }
            "#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(held, "clean adder must meet a zero budget: {claim}");
        assert_eq!(claim["measured"]["garbage_bits"], 0);
    }

    #[test]
    fn state_watching_fi_blows_the_budget() {
        // the predicate reads `v`, which both branches write — the
        // copy-and-select fallback leaves residual scratch.
        let (src, ast) = checked(
            r#"
            // @budget garbage_bits 0
            rev host fn f(st: i64, k: i64) -> i64 {
                var x = st;
                if x != 0 { x += 2; } else { x += 0; } fi (x != 0);
                return x;
            }
            host fn main() -> i64 { return 0; }
            "#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(!held, "residual scratch must fail a zero budget: {claim}");
        assert!(
            claim["measured"]["garbage_bits"].as_u64().unwrap_or(0) > 0,
            "the fallback leaves residual scratch: {claim}"
        );
        assert!(
            claim["violations"]
                .as_array()
                .map(|v| !v.is_empty())
                .unwrap_or(false)
        );
    }

    #[test]
    fn no_budget_is_vacuous() {
        let (src, ast) = checked("host fn main() -> i64 { return 0; }");
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(held);
        assert_eq!(claim["note"], "no @budget declared");
    }
}
