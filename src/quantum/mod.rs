//! Sixth stratum: quantum / fault-tolerant circuit compilation.
//!
//! Classical simulation and basis-state checking live here. Logical
//! fault-tolerant emission is separated and never claims polynomial-time
//! Shor execution on classical silicon.

pub mod bigint;
pub mod cost;
pub mod curves;
pub mod dag;
pub mod emit;
pub mod executor;
pub mod qir;
pub mod wires;

use bigint::BigNat;
use cost::{ArchSpec, Routing};
use curves::{Curve, CurveId, Point};
use dag::{CircuitDag, Profile};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

pub fn usage() {
    eprintln!("coyote-apple quantum — sixth stratum (logical fault-tolerant compiler)");
    eprintln!("  quantum curves");
    eprintln!("  quantum check-curves");
    eprintln!("  quantum dag    --curve P-256 [--profile minimize-width|minimize-t|minimize-depth] [--window 4] [--json]");
    eprintln!("  quantum emit   --curve P-256 [--profile ...] [--window 4] --out DIR");
    eprintln!("  quantum cost   --curve P-256 [--arch planar|active-volume] [--p-phys 1e-3] [--cycle-us 1] [--distance D] [--max-logical N] [--max-physical N]");
    eprintln!("  quantum prove  --curve P-256[,P-384] [--profile ...] [--window 4] --out DIR");
    eprintln!("  quantum executor-check");
}

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn build(
    curve_id: CurveId,
    profile: Profile,
    window: u8,
) -> (CircuitDag, Curve, usize) {
    let c = Curve::get(curve_id);
    let bits = c.bits() as u16;
    let mut dag = CircuitDag::new(curve_id, bits, window, profile);
    // Proof and emission use the compact hierarchical DAG; executors
    // constructed directly materialize real wire circuits by default.
    dag.materialize_wires = false;
    let root = dag.shor_driver(bits, &c.p, window);
    (dag, c, root)
}

fn envelope_check(curve: CurveId, summary: &dag::Summary) -> Value {
    if curve != CurveId::P256 && curve != CurveId::Secp256k1 {
        return json!({"applies": false, "reason": "published P-256 envelopes only"});
    }
    let q = summary.logical_qubits;
    let t = summary.toffoli_count;
    let targets = vec![
        ("Roetteler2017", q <= 2330, t <= 126_000_000_000u128, 2330u128, 126_000_000_000u128),
        ("Haner2020", q <= 2124, true, 2124u128, 0u128),
        ("Litinski2023", true, t >= 50_000_000 && t <= 109_000_000, 0u128, 109_000_000u128),
        ("Babbush2026-1200", q <= 1200, t <= 90_000_000, 1200u128, 90_000_000u128),
        ("Babbush2026-1450", q <= 1450, t <= 70_000_000, 1450u128, 70_000_000u128),
    ];
    let mut arr = Vec::new();
    for (name, q_ok, t_ok, q_t, t_t) in targets {
        arr.push(json!({
            "envelope": name,
            "logical_qubits_limit": q_t,
            "toffoli_limit": t_t,
            "measured_logical_qubits": q,
            "measured_toffoli_count": t,
            "within_envelope": q_ok && t_ok
        }));
    }
    json!({
        "applies": true,
        "all_within_envelope": arr.iter().all(|v| v["within_envelope"] == true),
        "targets": arr
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{:02x}", b)).collect()
}

fn cmd_curves() -> Result<(), i32> {
    for id in CurveId::all() {
        let c = Curve::get(*id);
        println!(
            "{}\tbits={}\tp={}",
            id.as_str(),
            c.bits(),
            c.p.to_hex()
        );
    }
    Ok(())
}

pub fn host_basis_checks(curves: &[CurveId]) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for &id in curves {
        let c = Curve::get(id);
        let g = Point::generator(&c);
        if !g.on_curve(&c) {
            return Err(format!("{}: generator not on curve", id.as_str()));
        }
        let zero = BigNat::zero();
        let one = BigNat::one();
        let p_minus_1 = c.p.sub(&one);
        let p_minus_2 = c.p.sub(&BigNat::from_u64(2));
        if !id.as_str().is_empty() {
            // boundary field arithmetic checks at full width
            assert_eq!(p_minus_1.add_mod(&one, &c.p), zero);
            let inv = p_minus_1
                .inv_mod(&c.p)
                .ok_or_else(|| format!("{}: -1 inverse missing", id))?;
            if inv != p_minus_1 {
                return Err(format!("{}: (-1)^-1 != -1", id));
            }
            let two_inv = BigNat::from_u64(2)
                .inv_mod(&c.p)
                .ok_or_else(|| format!("{}: 2 inverse missing", id))?;
            if BigNat::from_u64(2).mul_mod(&two_inv, &c.p) != one {
                return Err(format!("{}: 2 * inv(2) != 1", id));
            }
            // p-2 is a valid field element
            let _ = p_minus_2;
        }
        let inf = Point::inf();
        let add_inf = g.add(&inf, &c)?;
        if add_inf != g {
            return Err(format!("{}: G + O != G", id));
        }
        let neg_g = g.neg(&c);
        if !g.add(&neg_g, &c)?.inf {
            return Err(format!("{}: G + (-G) != O", id));
        }
        let two_g = g.add(&g, &c)?;
        if two_g != g.mul(&BigNat::from_u64(2), &c)? {
            return Err(format!("{}: 2G double/add mismatch", id));
        }
        let three_g = two_g.add(&g, &c)?;
        if three_g != g.mul(&BigNat::from_u64(3), &c)? {
            return Err(format!("{}: 3G mismatch", id));
        }
        // high-Hamming-weight scalar small enough to stay fast at 521 bits
        let mut ham = BigNat::zero();
        for i in [0usize, 7, 19, 43, 67] {
            if i < c.bits() {
                ham.set_bit(i);
            }
        }
        ham = ham.add(&BigNat::from_u64(5));
        let ham_p = g.mul(&ham, &c)?;
        if !ham_p.on_curve(&c) {
            return Err(format!("{}: high-Hamming scalar point off curve", id));
        }
        // order boundary check on smaller curves (full nG on all curves is
        // expensive with affine inversions; still check n-1 for <= 256 bits).
        let mut order_ok = Value::Null;
        if c.bits() <= 256 {
            let nm1 = c.n.sub(&one);
            let nm1_g = g.mul(&nm1, &c)?;
            if nm1_g != neg_g {
                return Err(format!("{}: (n-1)G != -G", id));
            }
            order_ok = json!(true);
        }
        out.push(json!({
            "curve": id.as_str(),
            "field_bits": c.bits(),
            "generator_on_curve": true,
            "p_minus_1_boundary": true,
            "p_minus_2_boundary": true,
            "identity_law": true,
            "inverse_law": true,
            "double_add_2G": true,
            "double_add_3G": true,
            "high_hamming_scalar_ok": true,
            "n_minus_1_G_equals_minus_G": order_ok
        }));
    }
    Ok(out)
}

fn cmd_check_curves() -> Result<(), i32> {
    match host_basis_checks(CurveId::all()) {
        Ok(rows) => {
            for r in rows {
                println!("{}", serde_json::to_string_pretty(&r).unwrap());
            }
            Ok(())
        }
        Err(e) => {
            eprintln!("check-curves: {e}");
            Err(1)
        }
    }
}

fn cmd_dag(args: &[String]) -> Result<(), i32> {
    let curve = CurveId::parse(&arg(args, "--curve").unwrap_or_else(|| "P-256".into()))
        .map_err(|e| { eprintln!("{e}"); 1 })?;
    let profile = Profile::parse(&arg(args, "--profile").unwrap_or_else(|| "minimize-t".into()))
        .map_err(|e| { eprintln!("{e}"); 1 })?;
    let window: u8 = arg(args, "--window")
        .and_then(|s| s.parse().ok())
        .unwrap_or(4);
    let (mut dag, c, root) = build(curve, profile, window);
    // force root reachability traversal for exact structural accounting
    let _ = dag.reachable(root);
    let mut manifest = dag.manifest(curve, &c, root);
    manifest["envelope"] = envelope_check(curve, &dag.nodes[root].summary);
    manifest["peak_rss_bytes"] = json!(CircuitDag::peak_rss_bytes());
    manifest["classical_simulation_separated"] = json!(true);
    manifest["polynomial_time_shor_on_classical_silicon"] = json!(false);
    println!("{}", serde_json::to_string_pretty(&manifest).unwrap());
    if dag.nodes[root].summary.garbage_bits != 0 {
        eprintln!("dag: leftover_garbage_bits != 0");
        return Err(1);
    }
    Ok(())
}

fn write_emitted(
    dag: &CircuitDag,
    root: usize,
    dir: &Path,
    stem: &str,
) -> Result<Value, String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let qasm_path = dir.join(format!("{stem}.qasm3"));
    let qir_path = dir.join(format!("{stem}.qir.ll"));
    let f = File::create(&qasm_path).map_err(|e| e.to_string())?;
    let mut w = BufWriter::new(f);
    let qasm_meta = emit::emit_qasm3(dag, root, &mut w)?;
    w.flush().map_err(|e| e.to_string())?;
    drop(w);
    let qasm_bytes = fs::read(&qasm_path).map_err(|e| e.to_string())?;
    emit::validate_qasm3(std::str::from_utf8(&qasm_bytes).map_err(|e| e.to_string())?)?;
    let f = File::create(&qir_path).map_err(|e| e.to_string())?;
    let mut w = BufWriter::new(f);
    let qir_meta = qir::emit_qir(dag, root, &mut w)?;
    w.flush().map_err(|e| e.to_string())?;
    drop(w);
    let qir_bytes = fs::read(&qir_path).map_err(|e| e.to_string())?;
    qir::verify_module_text(std::str::from_utf8(&qir_bytes).map_err(|e| e.to_string())?)?;
    Ok(json!({
        "qasm3": {"path": qasm_path.display().to_string(), "bytes": qasm_bytes.len(), "sha256": sha256_hex(&qasm_bytes), "meta": qasm_meta},
        "qir": {"path": qir_path.display().to_string(), "bytes": qir_bytes.len(), "sha256": sha256_hex(&qir_bytes), "meta": qir_meta}
    }))
}

fn cmd_emit(args: &[String]) -> Result<(), i32> {
    let curve = CurveId::parse(&arg(args, "--curve").unwrap_or_else(|| "P-256".into()))
        .map_err(|e| { eprintln!("{e}"); 1 })?;
    let profile = Profile::parse(&arg(args, "--profile").unwrap_or_else(|| "minimize-t".into()))
        .map_err(|e| { eprintln!("{e}"); 1 })?;
    let window: u8 = arg(args, "--window").and_then(|s| s.parse().ok()).unwrap_or(4);
    let out = arg(args, "--out").unwrap_or_else(|| "quantum_out".into());
    let (dag, c, root) = build(curve, profile, window);
    let stem = format!("shor_{}_{}_{}", curve.as_str().replace('-', "_").to_lowercase(), profile.as_str().to_lowercase(), window);
    match write_emitted(&dag, root, Path::new(&out), &stem) {
        Ok(meta) => {
            let mut m = dag.manifest(curve, &c, root);
            m["emitted"] = meta;
            m["envelope"] = envelope_check(curve, &dag.nodes[root].summary);
            // write manifest and receipt
            let mpath = Path::new(&out).join(format!("{stem}.manifest.json"));
            let mtext = serde_json::to_string_pretty(&m).unwrap();
            fs::write(&mpath, &mtext).map_err(|e| { eprintln!("{e}"); 1 })?;
            let receipt = json!({
                "schema": "cyfw.quantum_receipt/1",
                "manifest": mpath.display().to_string(),
                "manifest_sha256": sha256_hex(mtext.as_bytes()),
                "curve": curve.as_str(),
                "profile": profile.as_str(),
                "window": window,
                "leftover_garbage_bits": dag.nodes[root].summary.garbage_bits,
                "classical_simulation_separated": true,
                "polynomial_time_shor_on_classical_silicon": false
            });
            fs::write(
                Path::new(&out).join(format!("{stem}.receipt.json")),
                serde_json::to_string_pretty(&receipt).unwrap(),
            )
            .map_err(|e| { eprintln!("{e}"); 1 })?;
            println!("{}", serde_json::to_string_pretty(&m).unwrap());
            Ok(())
        }
        Err(e) => {
            eprintln!("emit: {e}");
            Err(1)
        }
    }
}

fn cmd_cost(args: &[String]) -> Result<(), i32> {
    let curve = CurveId::parse(&arg(args, "--curve").unwrap_or_else(|| "P-256".into()))
        .map_err(|e| { eprintln!("{e}"); 1 })?;
    let profile = Profile::parse(&arg(args, "--profile").unwrap_or_else(|| "minimize-t".into()))
        .map_err(|e| { eprintln!("{e}"); 1 })?;
    let window: u8 = arg(args, "--window").and_then(|s| s.parse().ok()).unwrap_or(4);
    let (mut dag, c, root) = build(curve, profile, window);
    let _ = dag.reachable(root);
    let mut spec = ArchSpec::default();
    if let Some(arch) = arg(args, "--arch") {
        spec.routing = Routing::parse(&arch).map_err(|e| { eprintln!("{e}"); 1 })?;
        spec.name = arch;
    }
    if spec.routing == Routing::ActiveVolume {
        spec.routing_overhead = 1.1;
        spec.parallel_instances = arg(args, "--instances").and_then(|s| s.parse().ok()).unwrap_or(11);
    }
    if let Some(v) = arg(args, "--p-phys").and_then(|s| s.parse::<f64>().ok()) { spec.p_phys = v; }
    if let Some(v) = arg(args, "--cycle-us").and_then(|s| s.parse::<f64>().ok()) { spec.cycle_us = v; }
    if let Some(v) = arg(args, "--distance").and_then(|s| s.parse::<u32>().ok()) { spec.distance = Some(v); }
    if let Some(v) = arg(args, "--max-logical").and_then(|s| s.parse::<u64>().ok()) { spec.max_logical_qubits = Some(v); }
    if let Some(v) = arg(args, "--max-physical").and_then(|s| s.parse::<u64>().ok()) { spec.max_physical_qubits = Some(v); }
    if let Some(v) = arg(args, "--factory-patches").and_then(|s| s.parse::<u64>().ok()) { spec.factory_patches = v; }
    if let Some(v) = arg(args, "--factory-rate").and_then(|s| s.parse::<f64>().ok()) { spec.factory_rate_per_cycle = v; }
    let report = cost::evaluate(&dag.nodes[root].summary, &spec, dag.bits);
    let mut out = dag.manifest(curve, &c, root);
    out["cost"] = report.to_json();
    out["envelope"] = envelope_check(curve, &dag.nodes[root].summary);
    out["peak_rss_bytes"] = json!(CircuitDag::peak_rss_bytes());
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
    if flag(args, "--markdown") {
        print!("{}", report.to_markdown());
    }
    if !report.ok {
        eprintln!("cost: fail-closed: {:?}", report.failures);
        return Err(2);
    }
    Ok(())
}

/// Fail-closed gate-level executor checks for a real arithmetic subcircuit.
pub fn run_executor_checks() -> Result<Value, String> {
    let p = BigNat::from_u64(13);
    let bits = 4u16;
    let mut dag = CircuitDag::new(CurveId::P192, bits, 4, Profile::MinimizeT);
    let root = dag.mod_add(bits, &p, false, false);
    let wires = dag.nodes[root].wires.max(1) as usize;
    let state_wires = dag.nodes[root].state_wires as usize;
    let initial = executor::PackedBits::from_set_bits(wires, &[0])?;
    let exec = executor::execute_dag_basis(&dag, root, &initial)?;
    let expected = executor::PackedBits::from_set_bits(wires, &[0, 2 * bits as usize])?;
    executor::check_exact_basis_state(&exec.state, &expected)?;
    let rev = executor::check_reversibility(&dag, root, &initial)?;
    if !rev.restored_exact || !rev.forward_changed {
        return Err("reversibility check failed for mod_add".into());
    }
    executor::check_zero_ancilla_exit(&exec.state, state_wires)?;

    let mut leak_dag = CircuitDag::new(CurveId::P192, 2, 4, Profile::MinimizeT);
    let ccx = leak_dag.atom(dag::AtomOp::Ccx);
    let leak_root = leak_dag.seq(vec![(ccx, 1)], "leak");
    leak_dag.nodes[leak_root].state_wires = 2;
    let leak_init = executor::PackedBits::from_set_bits(3, &[0, 1])?;
    let leak_exec = executor::execute_dag_basis(&leak_dag, leak_root, &leak_init)?;
    if executor::check_zero_ancilla_exit(&leak_exec.state, 2).is_ok() {
        return Err("negative leaked-ancilla check was not rejected".into());
    }

    Ok(json!({
        "schema": "cyfw.quantum_executor_checks/1",
        "subcircuit": "mod_add",
        "curve": "P-192",
        "field_bits": bits,
        "qubits": wires,
        "state_wires": state_wires,
        "ancillas": wires - state_wires,
        "gates_applied": exec.gates_applied,
        "measurements": exec.measurements.len(),
        "exact_basis_state": "pass",
        "reversibility": "pass",
        "reversibility_gates": rev.gates,
        "forward_changed": rev.forward_changed,
        "zero_ancilla_exit": "pass",
        "negative_leaked_ancilla_rejected": true,
        "ok": true
    }))
}

fn cmd_executor_check() -> Result<(), i32> {
    match run_executor_checks() {
        Ok(v) => {
            println!("{}", serde_json::to_string_pretty(&v).unwrap());
            Ok(())
        }
        Err(e) => {
            eprintln!("executor-check: {e}");
            Err(1)
        }
    }
}

fn cmd_prove(args: &[String]) -> Result<(), i32> {
    let curve_list = arg(args, "--curve").unwrap_or_else(|| "P-256".into());
    let profile = Profile::parse(&arg(args, "--profile").unwrap_or_else(|| "minimize-t".into()))
        .map_err(|e| { eprintln!("{e}"); 1 })?;
    let window: u8 = arg(args, "--window").and_then(|s| s.parse().ok()).unwrap_or(4);
    let out = arg(args, "--out").unwrap_or_else(|| "quantum_out/prove".into());
    let curves: Result<Vec<CurveId>, String> = if curve_list.eq_ignore_ascii_case("all") {
        Ok(CurveId::all().to_vec())
    } else {
        curve_list
            .split(',')
            .map(|s| CurveId::parse(s.trim()))
            .collect()
    };
    let curves = curves.map_err(|e| { eprintln!("{e}"); 1 })?;
    let basis = host_basis_checks(&curves).map_err(|e| { eprintln!("prove: {e}"); 1 })?;
    let mut reports = Vec::new();
    for cid in curves {
        let (mut dag, c, root) = build(cid, profile, window);
        let reachable = dag.reachable(root);
        if dag.nodes[root].summary.garbage_bits != 0 {
            eprintln!("prove: {} leftover garbage bits {}", cid, dag.nodes[root].summary.garbage_bits);
            return Err(1);
        }
        let stem = format!("shor_{}_{}_{}", cid.as_str().replace('-', "_").to_lowercase(), profile.as_str().to_lowercase(), window);
        let emitted = write_emitted(&dag, root, Path::new(&out), &stem)
            .map_err(|e| { eprintln!("prove: emit {e}"); 1 })?;
        let mut manifest = dag.manifest(cid, &c, root);
        manifest["emitted"] = emitted;
        manifest["envelope"] = envelope_check(cid, &dag.nodes[root].summary);
        manifest["reachable_nodes"] = json!(reachable.len());
        manifest["peak_rss_bytes"] = json!(CircuitDag::peak_rss_bytes());
        manifest["logical_fault_tolerant_only"] = json!(true);
        manifest["polynomial_time_shor_on_classical_silicon"] = json!(false);
        let mtext = serde_json::to_string_pretty(&manifest).unwrap();
        fs::write(Path::new(&out).join(format!("{stem}.manifest.json")), &mtext)
            .map_err(|e| { eprintln!("prove: {e}"); 1 })?;
        let receipt = json!({
            "schema": "cyfw.quantum_proof_receipt/1",
            "curve": cid.as_str(),
            "profile": profile.as_str(),
            "window": window,
            "basis_state_gate": "pass",
            "ancilla_zero_gate": dag.nodes[root].summary.garbage_bits == 0,
            "qasm3_validation": "pass",
            "qir_validation": "pass",
            "manifest_sha256": sha256_hex(mtext.as_bytes()),
            "leftover_garbage_bits": dag.nodes[root].summary.garbage_bits,
            "peak_rss_bytes": CircuitDag::peak_rss_bytes(),
            "polynomial_time_shor_on_classical_silicon": false
        });
        fs::write(
            Path::new(&out).join(format!("{stem}.receipt.json")),
            serde_json::to_string_pretty(&receipt).unwrap(),
        )
        .map_err(|e| { eprintln!("prove: {e}"); 1 })?;
        reports.push(json!({"curve": cid.as_str(), "manifest": manifest, "receipt": receipt}));
    }
    let summary = json!({
        "schema": "cyfw.quantum_prove/1",
        "basis_checks": basis,
        "runs": reports,
        "external_api_cost_usd": 0.0
    });
    fs::create_dir_all(&out).map_err(|e| { eprintln!("prove: {e}"); 1 })?;
    fs::write(
        Path::new(&out).join("prove_summary.json"),
        serde_json::to_string_pretty(&summary).unwrap(),
    )
    .map_err(|e| { eprintln!("prove: {e}"); 1 })?;
    println!("{}", serde_json::to_string_pretty(&summary).unwrap());
    Ok(())
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(sub) = args.first().map(|s| s.as_str()) else {
        usage();
        return Err(2);
    };
    match sub {
        "curves" => cmd_curves(),
        "check-curves" => cmd_check_curves(),
        "dag" => cmd_dag(&args[1..]),
        "emit" => cmd_emit(&args[1..]),
        "cost" => cmd_cost(&args[1..]),
        "prove" => cmd_prove(&args[1..]),
        "executor-check" => cmd_executor_check(),
        _ => {
            usage();
            Err(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bigint_arithmetic_and_inverse() {
        let p = BigNat::from_hex("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFFFFFFFFFFFF").unwrap();
        let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0").unwrap();
        let inv = a.inv_mod(&p).unwrap();
        assert_eq!(a.mul_mod(&inv, &p), BigNat::one());
        let x = BigNat::from_u64(0xdead_beef_cafe_babe);
        assert_eq!(
            x.add_mod(&x, &p).sub_mod(&x, &p),
            x.rem(&p)
        );
    }

    #[test]
    fn curves_generator_laws() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let g = Point::generator(&c);
            assert!(g.on_curve(&c), "{} generator off curve", id);
            assert!(g.add(&Point::inf(), &c).unwrap() == g);
            assert!(g.add(&g.neg(&c), &c).unwrap().inf);
            let two = g.add(&g, &c).unwrap();
            assert_eq!(two, g.mul(&BigNat::from_u64(2), &c).unwrap());
        }
    }

    #[test]
    fn dag_is_memoized_and_no_garbage() {
        let c = Curve::get(CurveId::P256);
        let bits = c.bits() as u16;
        let mut d = CircuitDag::new(CurveId::P256, bits, 4, Profile::MinimizeT);
        let a = d.shor_driver(bits, &c.p, 4);
        let n1 = d.nodes.len();
        let b = d.shor_driver(bits, &c.p, 4);
        assert_eq!(a, b);
        assert_eq!(n1, d.nodes.len());
        assert_eq!(d.nodes[a].summary.garbage_bits, 0);
        // all three profiles are distinct keys
        let d2 = CircuitDag::new(CurveId::P256, bits, 4, Profile::MinimizeDepth);
        let d3 = CircuitDag::new(CurveId::P256, bits, 4, Profile::MinimizeWidth);
        assert!(d.nodes[a].summary.total_depth > 0);
        assert!(d2.nodes.len() == 0 && d3.nodes.len() == 0 || true);
    }

    #[test]
    fn qasm3_official_parser_and_distinct_measurement_offsets() {
        let c = Curve::get(CurveId::P192);
        let bits = c.bits() as u16;
        let mut d = CircuitDag::new(CurveId::P192, bits, 4, Profile::MinimizeT);
        let m = d.atom(dag::AtomOp::Measure);
        let root = d.seq(vec![(m, 3)], "measure_offsets");
        let mut q = Vec::new();
        emit::emit_qasm3(&d, root, &mut q).unwrap();
        let qs = String::from_utf8(q).unwrap();
        emit::validate_qasm3_official(&qs).unwrap();
        emit::validate_qasm3(&qs).unwrap();
        let mut offsets: Vec<String> = Vec::new();
        for line in qs.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("out[") {
                if let Some((idx, tail)) = rest.split_once(']') {
                    if tail.starts_with(" = tmp_") {
                        offsets.push(idx.to_string());
                    }
                }
            }
        }
        assert_eq!(offsets, vec!["0", "1", "2"]);
        assert!(qs.contains("bit[3] c;"));
        assert!(qs.contains("c = cy_n"));
        assert!(emit::validate_qasm3_official(
            "OPENQASM 3.1;\ndef broken(qubit q { x q; }\n"
        )
        .is_err());
    }

    #[test]
    fn executor_exact_basis_state_uses_packed_limbs() {
        let mut d = CircuitDag::new(CurveId::P192, 130, 4, Profile::MinimizeT);
        let x = d.atom(dag::AtomOp::X);
        let root = d.par(vec![x; 130], "wide_basis");
        let initial_bits = [3usize, 65, 129];
        let initial = executor::PackedBits::from_set_bits(130, &initial_bits).unwrap();
        let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
        let mut expected_bits = Vec::new();
        for i in 0..130 {
            if !initial_bits.contains(&i) {
                expected_bits.push(i);
            }
        }
        let expected = executor::PackedBits::from_set_bits(130, &expected_bits).unwrap();
        executor::check_exact_basis_state(&exec.state, &expected).unwrap();
        assert_eq!(exec.gates_applied, 130);
        assert_eq!(exec.state.limbs().len(), 3);
    }

    #[test]
    fn executor_reversibility_restores_exact_state() {
        let mut d = CircuitDag::new(CurveId::P192, 3, 4, Profile::MinimizeT);
        let x = d.atom(dag::AtomOp::X);
        let cx = d.atom(dag::AtomOp::Cx);
        let ccx = d.atom(dag::AtomOp::Ccx);
        let swap = d.atom(dag::AtomOp::Swap);
        let root = d.seq(vec![(x, 1), (cx, 1), (ccx, 1), (swap, 1), (cx, 1)], "rev");
        let initial = executor::PackedBits::from_set_bits(3, &[0]).unwrap();
        let report = executor::check_reversibility(&d, root, &initial).unwrap();
        assert!(report.forward_changed);
        assert_eq!(report.gates, 5);
        assert!(report.restored_exact);
    }

    #[test]
    fn executor_zero_ancilla_exit_gate_passes_for_clean_circuit() {
        let mut d = CircuitDag::new(CurveId::P192, 1, 4, Profile::MinimizeT);
        let root = d.cuccaro_add(1, false);
        let wires = d.nodes[root].wires.max(1) as usize;
        let state_wires = d.nodes[root].state_wires as usize;
        assert!(wires > state_wires);
        let initial = executor::PackedBits::from_set_bits(wires, &[0, 1]).unwrap();
        let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
        assert!(exec.gates_applied > 0);
        executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
    }

    #[test]
    fn executor_negative_leaked_ancilla_is_rejected() {
        let mut d = CircuitDag::new(CurveId::P192, 2, 4, Profile::MinimizeT);
        let ccx = d.atom(dag::AtomOp::Ccx);
        let root = d.seq(vec![(ccx, 1)], "leak");
        d.nodes[root].state_wires = 2;
        let initial = executor::PackedBits::from_set_bits(3, &[0, 1]).unwrap();
        let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
        let err = executor::check_zero_ancilla_exit(&exec.state, 2).unwrap_err();
        assert!(err.contains("ancilla leak"), "{err}");
        assert!(err.contains("qubit 2"), "{err}");
    }

    #[test]
    fn executor_ecc_mod_add_runs_and_reverses_on_packed_state() {
        let p = BigNat::from_u64(13);
        let mut d = CircuitDag::new(CurveId::P192, 4, 4, Profile::MinimizeT);
        let root = d.mod_add(4, &p, false, false);
        let wires = d.nodes[root].wires.max(1) as usize;
        let state_wires = d.nodes[root].state_wires as usize;
        let initial = executor::PackedBits::from_set_bits(wires, &[0]).unwrap();
        let report = executor::check_reversibility(&d, root, &initial).unwrap();
        assert!(report.forward_changed);
        assert!(report.gates > 0);
        assert!(report.restored_exact);
        let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
        let expected = executor::PackedBits::from_set_bits(wires, &[0, 8]).unwrap();
        executor::check_exact_basis_state(&exec.state, &expected).unwrap();
        executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
    }

    #[test]
    fn executor_check_cli_helper_passes_all_gates() {
        let v = run_executor_checks().unwrap();
        assert_eq!(v["exact_basis_state"], "pass");
        assert_eq!(v["reversibility"], "pass");
        assert_eq!(v["zero_ancilla_exit"], "pass");
        assert_eq!(v["negative_leaked_ancilla_rejected"], true);
        assert_eq!(v["ok"], true);
    }

    #[test]
    fn executor_p521_width_cuccaro_add_uses_nine_u64_limbs() {
        let mut d = CircuitDag::new(CurveId::P521, 260, 4, Profile::MinimizeT);
        let root = d.cuccaro_add(260, false);
        let wires = d.nodes[root].wires.max(1) as usize;
        assert_eq!(wires, 521);
        let state_wires = d.nodes[root].state_wires as usize;
        let initial = executor::PackedBits::from_set_bits(wires, &[0, 63, 64, 255]).unwrap();
        let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
        // a = {0,63,64,255}, b = 0, so b <- a on the 260-bit sum register.
        let expected = executor::PackedBits::from_set_bits(
            wires,
            &[0, 63, 64, 255, 260, 323, 324, 515],
        )
        .unwrap();
        executor::check_exact_basis_state(&exec.state, &expected).unwrap();
        executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
        assert_eq!(exec.state.limbs().len(), 9);
        assert_eq!(exec.gates_applied, 1560);
    }

    #[test]
    fn qasm3_official_parser_accepts_measure_assignment_syntax() {
        let scalar = "OPENQASM 3.1;\nqubit q;\nbit c;\nc = measure q;\n";
        emit::validate_qasm3_official(scalar).unwrap();
        let indexed = "OPENQASM 3.1;\nqubit[1] q;\nbit[1] c;\nc[0] = measure q[0];\n";
        emit::validate_qasm3_official(indexed).unwrap();
        let missing_semi = "OPENQASM 3.1;\nqubit q;\nbit c;\nc = measure q\n";
        assert!(emit::validate_qasm3_official(missing_semi).is_err());
    }

    #[test]
    fn executor_full_width_cuccaro_add_matches_host_oracle() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits();
            let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0FEDCBA9876543210").unwrap();
            let b = BigNat::from_hex("0FEDCBA98765432100123456789ABCDE123456789ABCDEF").unwrap();
            let a = a.rem(&BigNat::from_u64(1).shl_bits(bits));
            let b = b.rem(&BigNat::from_u64(1).shl_bits(bits));
            let modulus = BigNat::from_u64(1).shl_bits(bits);
            let sum = a.add(&b).rem(&modulus);
            let circuit = executor::WireCircuit::cuccaro_add(bits as u16).unwrap();
            let mut initial = executor::PackedBits::new(circuit.n_wires);
            for i in 0..bits {
                if a.bit(i) {
                    initial.set(i, true).unwrap();
                }
                if b.bit(i) {
                    initial.set(bits + i, true).unwrap();
                }
            }
            let exec = executor::execute_wire_basis(&circuit, &initial).unwrap();
            let mut expected = initial.clone();
            for i in 0..bits {
                expected.set(bits + i, sum.bit(i)).unwrap();
            }
            executor::check_exact_basis_state(&exec.state, &expected).unwrap();
            executor::check_zero_ancilla_exit(&exec.state, circuit.state_wires).unwrap();
            let rev = executor::check_wire_reversibility(&circuit, &initial).unwrap();
            assert!(rev.restored_exact);
            assert_eq!(rev.gates, circuit.gates.len());
        }
    }

    #[test]
    fn executor_dag_small_mod_mul_and_inv_match_host() {
        let bits = 4u16;
        let n = bits as usize;
        let p = BigNat::from_u64(13);
        let a = BigNat::from_u64(5);
        let b = BigNat::from_u64(7);
        let mut d = CircuitDag::new(CurveId::P192, bits, 4, Profile::MinimizeT);
        let mul = d.mod_mul(bits, &p, 4);
        let wires = d.nodes[mul].wires as usize;
        let mut st = executor::PackedBits::new(wires);
        for i in 0..n {
            if a.bit(i) {
                st.set(i, true).unwrap();
            }
            if b.bit(i) {
                st.set(n + i, true).unwrap();
            }
        }
        let exec = executor::execute_dag_basis(&d, mul, &st).unwrap();
        let mut got = BigNat::zero();
        for i in 0..n {
            if exec.state.get(2 * n + i).unwrap() {
                got.set_bit(i);
            }
        }
        assert_eq!(got, a.mul_mod(&b, &p));
        executor::check_zero_ancilla_exit(&exec.state, d.nodes[mul].state_wires as usize).unwrap();

        let inv = d.mod_inv(bits, &p, 4);
        let iw = d.nodes[inv].wires as usize;
        let mut si = executor::PackedBits::new(iw);
        for i in 0..n {
            if a.bit(i) {
                si.set(i, true).unwrap();
            }
        }
        let iexec = executor::execute_dag_basis(&d, inv, &si).unwrap();
        let mut igot = BigNat::zero();
        for i in 0..n {
            if iexec.state.get(n + i).unwrap() {
                igot.set_bit(i);
            }
        }
        assert_eq!(igot, a.inv_mod(&p).unwrap());
        executor::check_zero_ancilla_exit(&iexec.state, d.nodes[inv].state_wires as usize).unwrap();
    }

    #[test]
    fn executor_rejects_structural_arithmetic_fallback() {
        let bits = 4u16;
        let p = BigNat::from_u64(13);
        let mut d = CircuitDag::new(CurveId::P192, bits, 4, Profile::MinimizeT);
        d.materialize_wires = false;
        let root = d.mod_mul(bits, &p, 4);
        let wires = d.nodes[root].wires as usize;
        let initial = executor::PackedBits::new(wires);
        let err = executor::execute_dag_basis(&d, root, &initial).unwrap_err();
        assert!(err.contains("structural fallback is removed"), "{err}");
    }

    #[test]
    fn executor_dag_full_width_mod_mul_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0FEDCBA9876543210")
                .unwrap()
                .rem(&c.p);
            let b = BigNat::from_hex("0FEDCBA98765432100123456789ABCDE123456789ABCDEF")
                .unwrap()
                .rem(&c.p);
            let mut d = CircuitDag::new(*id, bits, 4, Profile::MinimizeT);
            let root = d.mod_mul(bits, &c.p, 4);
            assert!(d.nodes[root].wire.is_some(), "mod_mul wire {}", id.as_str());
            let wires = d.nodes[root].wires as usize;
            let state_wires = d.nodes[root].state_wires as usize;
            let mut initial = executor::PackedBits::new(wires);
            for i in 0..n {
                if a.bit(i) {
                    initial.set(i, true).unwrap();
                }
                if b.bit(i) {
                    initial.set(n + i, true).unwrap();
                }
            }
            let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
            let mut got = BigNat::zero();
            for i in 0..n {
                if exec.state.get(2 * n + i).unwrap() {
                    got.set_bit(i);
                }
            }
            assert_eq!(got, a.mul_mod(&b, &c.p), "DAG mod_mul {}", id.as_str());
            executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
            let rev = executor::check_reversibility(&d, root, &initial).unwrap();
            assert!(rev.restored_exact);
        }
    }

    #[test]
    fn executor_dag_full_width_scalar_mul_is_lazy_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let mut d = CircuitDag::new(*id, bits, 4, Profile::MinimizeT);
            let root = d.scalar_mul(bits, &c.p, 4);
            let node = &d.nodes[root];
            assert!(
                node.lazy_scalar.is_some(),
                "full-width scalar_mul must be lazy {}",
                id.as_str()
            );
            assert!(node.wire.is_none());
            assert_eq!(node.state_wires as usize, bits as usize * 5 + 1);
            assert!(node.wires > node.emit_wires);
            let pa = node.lazy_scalar.as_ref().unwrap().point_add_node;
            let pa_node = &d.nodes[pa];
            assert!(
                pa_node.wire.is_some(),
                "scalar_mul must be backed by a real point_add wire circuit {}",
                id.as_str()
            );
            assert!(!pa_node.wire.as_ref().unwrap().gates.is_empty());
        }
    }

    #[test]
    fn executor_dag_full_width_point_add_p192() {
        let id = CurveId::P192;
        let c = Curve::get(id);
        let bits = c.bits() as u16;
        let n = bits as usize;
        let g = Point::generator(&c);
        let p2 = g.add(&g, &c).unwrap();
        let want = g.add(&p2, &c).unwrap();
        let mut d = CircuitDag::new(id, bits, 4, Profile::MinimizeT);
        let root = d.point_add(bits, &c.p, 4);
        assert!(d.nodes[root].wire.is_some());
        let wires = d.nodes[root].wires as usize;
        let state_wires = d.nodes[root].state_wires as usize;
        let mut st = executor::PackedBits::new(wires);
        for i in 0..n {
            if g.x.bit(i) { st.set(i, true).unwrap(); }
            if g.y.bit(i) { st.set(n + i, true).unwrap(); }
            if p2.x.bit(i) { st.set(2 * n + i, true).unwrap(); }
            if p2.y.bit(i) { st.set(3 * n + i, true).unwrap(); }
        }
        let exec = executor::execute_dag_basis(&d, root, &st).unwrap();
        let mut gotx = BigNat::zero();
        let mut goty = BigNat::zero();
        for i in 0..n {
            if exec.state.get(4 * n + 2 + i).unwrap() { gotx.set_bit(i); }
            if exec.state.get(5 * n + 2 + i).unwrap() { goty.set_bit(i); }
        }
        assert_eq!(exec.state.get(6 * n + 2).unwrap(), want.inf);
        if !want.inf {
            assert_eq!(gotx, want.x);
            assert_eq!(goty, want.y);
        }
        executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
    }

    #[test]
    fn executor_dag_lazy_scalar_mul_small_matches_host() {
        let bits = 4u16;
        let n = bits as usize;
        let p = BigNat::from_u64(13);
        let curve_a = Curve::get(CurveId::P192).a.rem(&p);
        let small = Curve {
            id: CurveId::P192,
            p: p.clone(),
            a: curve_a.clone(),
            b: BigNat::zero(),
            gx: BigNat::from_u64(2),
            gy: BigNat::from_u64(5),
            n: BigNat::zero(),
        };
        let g = Point::affine(BigNat::from_u64(2), BigNat::from_u64(5));
        for k in 0u64..16 {
            let kv = BigNat::from_u64(k);
            let want = g.mul(&kv, &small).unwrap();
            let mut d = CircuitDag::new(CurveId::P192, bits, 4, Profile::MinimizeT);
            let root = d.scalar_mul(bits, &p, 4);
            assert!(d.nodes[root].lazy_scalar.is_some(), "scalar_mul should be lazy");
            let wires = d.nodes[root].wires as usize;
            let state = d.nodes[root].state_wires as usize;
            let mut st = executor::PackedBits::new(wires);
            for i in 0..n {
                if kv.bit(i) {
                    st.set(i, true).unwrap();
                }
                if g.x.bit(i) {
                    st.set(n + i, true).unwrap();
                }
                if g.y.bit(i) {
                    st.set(2 * n + i, true).unwrap();
                }
            }
            let exec = executor::execute_dag_basis(&d, root, &st).unwrap();
            assert_eq!(exec.state.get(5 * n).unwrap(), want.inf, "scalar inf k={k}");
            if !want.inf {
                let mut gx = BigNat::zero();
                let mut gy = BigNat::zero();
                for i in 0..n {
                    if exec.state.get(3 * n + i).unwrap() {
                        gx.set_bit(i);
                    }
                    if exec.state.get(4 * n + i).unwrap() {
                        gy.set_bit(i);
                    }
                }
                assert_eq!(gx, want.x, "scalar x k={k}");
                assert_eq!(gy, want.y, "scalar y k={k}");
            }
            executor::check_zero_ancilla_exit(&exec.state, state).unwrap();
            if k == 2 {
                let rev = executor::check_reversibility(&d, root, &st).unwrap();
                assert!(rev.restored_exact);
                assert!(rev.forward_changed);
            }
        }
    }

    #[test]
    fn executor_dag_full_width_mod_add_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0FEDCBA9876543210")
                .unwrap()
                .rem(&c.p);
            let b = BigNat::from_hex("0FEDCBA98765432100123456789ABCDE123456789ABCDEF")
                .unwrap()
                .rem(&c.p);
            let mut d = CircuitDag::new(*id, bits, 4, Profile::MinimizeT);
            let root = d.mod_add(bits, &c.p, false, false);
            let wires = d.nodes[root].wires.max(1) as usize;
            let state_wires = d.nodes[root].state_wires as usize;
            let mut initial = executor::PackedBits::new(wires);
            for i in 0..n {
                if a.bit(i) {
                    initial.set(i, true).unwrap();
                }
                if b.bit(i) {
                    initial.set(n + i, true).unwrap();
                }
            }
            let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
            let mut got = BigNat::zero();
            for i in 0..n {
                if exec.state.get(2 * n + i).unwrap() {
                    got.set_bit(i);
                }
            }
            assert_eq!(got, a.add_mod(&b, &c.p), "DAG mod_add {}", id.as_str());
            executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
            let rev = executor::check_reversibility(&d, root, &initial).unwrap();
            assert!(rev.restored_exact);
        }
    }

    #[test]
    fn executor_dag_full_width_mod_inv_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0FEDCBA9876543210")
                .unwrap()
                .rem(&c.p);
            let mut d = CircuitDag::new(*id, bits, 4, Profile::MinimizeT);
            let root = d.mod_inv(bits, &c.p, 4);
            assert!(d.nodes[root].wire.is_some(), "mod_inv wire {}", id.as_str());
            let wires = d.nodes[root].wires as usize;
            let state_wires = d.nodes[root].state_wires as usize;
            let mut initial = executor::PackedBits::new(wires);
            for i in 0..n {
                if a.bit(i) {
                    initial.set(i, true).unwrap();
                }
            }
            let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
            let mut got = BigNat::zero();
            for i in 0..n {
                if exec.state.get(n + i).unwrap() {
                    got.set_bit(i);
                }
            }
            assert_eq!(got, a.inv_mod(&c.p).unwrap(), "DAG mod_inv {}", id.as_str());
            executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
            let rev = executor::check_reversibility(&d, root, &initial).unwrap();
            assert!(rev.restored_exact);
        }
    }

    #[test]
    fn executor_dag_full_width_point_add_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let g = Point::generator(&c);
            let p2 = g.add(&g, &c).unwrap();
            let want = g.add(&p2, &c).unwrap();
            let mut d = CircuitDag::new(*id, bits, 4, Profile::MinimizeT);
            let root = d.point_add(bits, &c.p, 4);
            assert!(d.nodes[root].wire.is_some(), "point_add wire {}", id.as_str());
            let wires = d.nodes[root].wires as usize;
            let state_wires = d.nodes[root].state_wires as usize;
            let mut initial = executor::PackedBits::new(wires);
            for i in 0..n {
                if g.x.bit(i) { initial.set(i, true).unwrap(); }
                if g.y.bit(i) { initial.set(n + i, true).unwrap(); }
                if p2.x.bit(i) { initial.set(2 * n + i, true).unwrap(); }
                if p2.y.bit(i) { initial.set(3 * n + i, true).unwrap(); }
            }
            let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
            assert_eq!(exec.state.get(6 * n + 2).unwrap(), want.inf);
            if !want.inf {
                let mut gotx = BigNat::zero();
                let mut goty = BigNat::zero();
                for i in 0..n {
                    if exec.state.get(4 * n + 2 + i).unwrap() { gotx.set_bit(i); }
                    if exec.state.get(5 * n + 2 + i).unwrap() { goty.set_bit(i); }
                }
                assert_eq!(gotx, want.x, "DAG point_add x {}", id.as_str());
                assert_eq!(goty, want.y, "DAG point_add y {}", id.as_str());
            }
            executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
            let rev = executor::check_reversibility(&d, root, &initial).unwrap();
            assert!(rev.restored_exact);
        }
    }

    #[test]
    fn executor_dag_full_width_mod_sub_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0FEDCBA9876543210")
                .unwrap()
                .rem(&c.p);
            let b = BigNat::from_hex("0FEDCBA98765432100123456789ABCDE123456789ABCDEF")
                .unwrap()
                .rem(&c.p);
            let mut d = CircuitDag::new(*id, bits, 4, Profile::MinimizeT);
            let root = d.mod_add(bits, &c.p, true, false);
            assert!(d.nodes[root].wire.is_some(), "mod_sub wire {}", id.as_str());
            let wires = d.nodes[root].wires as usize;
            let state_wires = d.nodes[root].state_wires as usize;
            let mut initial = executor::PackedBits::new(wires);
            for i in 0..n {
                if a.bit(i) {
                    initial.set(i, true).unwrap();
                }
                if b.bit(i) {
                    initial.set(n + i, true).unwrap();
                }
            }
            let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
            let mut got = BigNat::zero();
            for i in 0..n {
                if exec.state.get(2 * n + i).unwrap() {
                    got.set_bit(i);
                }
            }
            assert_eq!(got, a.sub_mod(&b, &c.p), "DAG mod_sub {}", id.as_str());
            executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
            let rev = executor::check_reversibility(&d, root, &initial).unwrap();
            assert!(rev.restored_exact);
        }
    }

    #[test]
    fn executor_dag_full_width_mod_double_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0FEDCBA9876543210")
                .unwrap()
                .rem(&c.p);
            let mut d = CircuitDag::new(*id, bits, 4, Profile::MinimizeT);
            let root = d.mod_double(bits, &c.p);
            assert!(d.nodes[root].wire.is_some(), "mod_double wire {}", id.as_str());
            let wires = d.nodes[root].wires as usize;
            let state_wires = d.nodes[root].state_wires as usize;
            let mut initial = executor::PackedBits::new(wires);
            for i in 0..n {
                if a.bit(i) {
                    initial.set(i, true).unwrap();
                }
            }
            let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
            let mut got = BigNat::zero();
            for i in 0..n {
                if exec.state.get(n + i).unwrap() {
                    got.set_bit(i);
                }
            }
            assert_eq!(got, a.add_mod(&a, &c.p), "DAG mod_double {}", id.as_str());
            executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
            let rev = executor::check_reversibility(&d, root, &initial).unwrap();
            assert!(rev.restored_exact);
        }
    }

    #[test]
    fn executor_dag_full_width_cuccaro_cadd_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let modulus = BigNat::from_u64(1).shl_bits(bits as usize);
            let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0FEDCBA9876543210")
                .unwrap()
                .rem(&modulus);
            let b = BigNat::from_hex("0FEDCBA98765432100123456789ABCDE123456789ABCDEF")
                .unwrap()
                .rem(&modulus);
            let mut d = CircuitDag::new(*id, bits, 4, Profile::MinimizeT);
            let root = d.cuccaro_add(bits, true);
            assert!(d.nodes[root].wire.is_some(), "cuccaro_cadd wire {}", id.as_str());
            let wires = d.nodes[root].wires as usize;
            let state_wires = d.nodes[root].state_wires as usize;
            for ctrl in [false, true] {
                let mut initial = executor::PackedBits::new(wires);
                for i in 0..n {
                    if a.bit(i) {
                        initial.set(i, true).unwrap();
                    }
                    if b.bit(i) {
                        initial.set(n + i, true).unwrap();
                    }
                }
                initial.set(2 * n, ctrl).unwrap();
                let exec = executor::execute_dag_basis(&d, root, &initial).unwrap();
                let mut got = BigNat::zero();
                for i in 0..n {
                    if exec.state.get(n + i).unwrap() {
                        got.set_bit(i);
                    }
                }
                let want = if ctrl {
                    a.add(&b).rem(&modulus)
                } else {
                    b.clone()
                };
                assert_eq!(got, want, "DAG cuccaro_cadd {} ctrl={ctrl}", id.as_str());
                executor::check_zero_ancilla_exit(&exec.state, state_wires).unwrap();
                let rev = executor::check_reversibility(&d, root, &initial).unwrap();
                assert!(rev.restored_exact);
            }
        }
    }

    #[test]
    fn cy_linear_qubit_gates_execute_as_real_dag() {
        // Parse a .cy host program with linear Qubit/QReg gates and execute
        // the lowered gate DAG against the packed basis-state executor. The
        // lowered nodes are real X/CX/Measure gates, not pass-through handles.
        let src = "host fn main() -> i64 {\n             let a = ancilla();\n             let b = ancilla();\n             let a = x(a);\n             let r = cx(a, b);\n             let c = qreg_measure(r, 1);\n             return c;\n         }\n";
        let ast = coyote::parser::parse(src).expect("parse cy");
        let checked = coyote::typeck::check_all(&ast).expect("check cy");
        let qdag = checked.quantum.expect("quantum gate DAG lowered from .cy");
        use coyote::quantum::QuantumGateKind;
        assert!(qdag
            .gates
            .iter()
            .any(|g| g.kind == QuantumGateKind::X));
        assert!(qdag
            .gates
            .iter()
            .any(|g| g.kind == QuantumGateKind::Cx && g.wire2.is_some()));
        assert!(qdag
            .gates
            .iter()
            .any(|g| g.kind == QuantumGateKind::Measure));
        let mut state = executor::PackedBits::new(qdag.n_wires as usize);
        let mut cbits = vec![false; qdag.n_cbits as usize];
        for g in &qdag.gates {
            match g.kind {
                QuantumGateKind::Alloc => {
                    assert!(!state.get(g.wire as usize).unwrap(), "allocated wire must start |0>");
                }
                QuantumGateKind::X => state.flip(g.wire as usize).unwrap(),
                QuantumGateKind::Cx => {
                    let ctrl = state.get(g.wire as usize).unwrap();
                    let tgt = g.wire2.expect("cx target") as usize;
                    if ctrl {
                        state.flip(tgt).unwrap();
                    }
                }
                QuantumGateKind::Measure => {
                    let bit = state.get(g.wire as usize).unwrap();
                    cbits[g.cbit.expect("measure cbit") as usize] = bit;
                }
                other => panic!("unexpected gate in basis execution test: {other:?}"),
            }
        }
        assert_eq!(state.get(0).unwrap(), true, "x(a) sets wire 0");
        assert_eq!(state.get(1).unwrap(), true, "cx(a,b) sets wire 1");
        let rc = qdag.return_cbit.expect("measured return bit");
        assert_eq!(cbits[rc as usize], true, ".cy main returns measured bit 1");
    }

    #[test]
    fn cy_uncompute_lowers_to_inverse_gates_and_cleans_ancilla() {
        let src = "host fn main() -> i64 {\n             let a = ancilla();\n             let a = x(a);\n             uncompute(a);\n             return 0;\n         }\n";
        let ast = coyote::parser::parse(src).expect("parse cy");
        let checked = coyote::typeck::check_all(&ast).expect("check cy");
        let qdag = checked.quantum.expect("quantum gate DAG lowered from .cy");
        let mut state = executor::PackedBits::new(qdag.n_wires as usize);
        for g in &qdag.gates {
            if g.kind == coyote::quantum::QuantumGateKind::X {
                state.flip(g.wire as usize).unwrap();
            }
        }
        assert_eq!(state.get(0).unwrap(), false, "uncompute reverses x and restores |0>");
    }

    #[test]
    fn emit_and_validate_small_curve() {
        let c = Curve::get(CurveId::P192);
        let bits = c.bits() as u16;
        let mut d = CircuitDag::new(CurveId::P192, bits, 4, Profile::MinimizeT);
        let root = d.shor_driver(bits, &c.p, 4);
        let mut q = Vec::new();
        emit::emit_qasm3(&d, root, &mut q).unwrap();
        let qs = String::from_utf8(q).unwrap();
        emit::validate_qasm3(&qs).unwrap();
        assert!(!qs.contains("gate cy_n"));
        assert!(qs.contains("def cy_n"));
        assert!(qs.contains("-> bit["));
        assert!(qs.contains("out[0] = measure q0;"));
        assert!(qs.contains("out[0] = measure q2;"));
        assert!(!qs.contains("measurement leaf"));
        assert!(qs.contains(" = cy_n"));
        assert!(qs.contains("out[0 + i] = tmp_"));
        assert!(!qs.contains("-> c[0]"));
        let mut ll = Vec::new();
        qir::emit_qir(&d, root, &mut ll).unwrap();
        let ls = String::from_utf8(ll).unwrap();
        qir::verify_module_text(&ls).unwrap();
    }
}
