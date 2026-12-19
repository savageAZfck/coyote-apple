//! `coyote-apple revscale <file.cy> [--fn name] [--lanes N] [--steps N]
//!    [--tapes N] [--stream] [--naive] [--baseline] [--json]`
//!
//! Phase 7 — scale, streaming, and parallel tapes for the reversible
//! tensor rung.
//!
//! The command reads the tensor `rev fn` schedule (`v ^= <ctx alias>`,
//! one CNOT column per lane per bit, the exact class `rev_emit --tensor`
//! lowers) and *verifies* that its native schedule expands to the same
//! gate list `rev_emit` emits at the model width. It then runs that
//! schedule at the requested `--lanes`:
//!
//!   * **bounded memory** — the inverse is the reversed schedule, so the
//!     forward trajectory is never stored. Live state is `lanes × 4`
//!     bytes, independent of `--steps`. `--naive` prints the tape a
//!     store-every-step baseline would need, making the saving explicit.
//!   * **streaming certificate** — with `--stream` every forward step is
//!     folded into one running SHA-256, so the digest commits to the
//!     whole trajectory while only one step is resident.
//!   * **parallel tapes** — `--tapes N` runs N independent trajectories
//!     concurrently on threads; every tape recovers bit-exactly.
//!
//! `--baseline` also runs a float MD integrator (velocity Verlet, f64)
//! forward then backward and reports its residual `max|Δ|`. The
//! reversible chain's residual is exactly zero; the float baseline's is
//! not.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::time::Instant;

use coyote::ast::{AssignOp, Target};
use coyote::typeck::{Checked, TExpr, TStmt};

/// One xor-coupling schedule: the port indices `v ^= <alias>` names, in
/// program order, plus the wire map that proves it matches the emitted
/// netlist at the model width.
struct Schedule {
    name: String,
    lanes: usize,
    ports: Vec<String>,
    ops: Vec<usize>,
    bits: usize,
    netlist_cnot: usize,
}

fn dims_len(ty: &coyote::typeck::CTy) -> usize {
    ty.dims.iter().copied().product::<i64>().max(1) as usize
}

fn extract(ck: &Checked, only: Option<&str>) -> Result<Schedule, String> {
    let bits = 32usize;
    for (name, tp) in &ck.ane {
        if name.ends_with("_inv") {
            continue;
        }
        let is_tensor = tp.target == Target::Rev
            && tp
                .ios
                .first()
                .map(|(_, _, ty)| !ty.dims.is_empty())
                .unwrap_or(false);
        if !is_tensor {
            continue;
        }
        if let Some(want) = only {
            if name != want {
                continue;
            }
        }
        let state_port = tp.ios[0].0.clone();
        let lanes = dims_len(&tp.ios[0].2);
        let ports: Vec<String> = tp.ios.iter().map(|(p, _, _)| p.clone()).collect();
        let mut offsets = Vec::with_capacity(ports.len());
        let mut acc = 0usize;
        for (_, _, ty) in &tp.ios {
            offsets.push(acc);
            acc += dims_len(ty) * bits;
        }
        // all ports must share the model width for the lane-identical
        // expansion to be exact.
        if tp.ios.iter().any(|(_, _, ty)| dims_len(ty) != lanes) {
            continue;
        }

        let mut aliases: HashMap<String, String> = HashMap::new();
        for p in &ports {
            aliases.insert(p.clone(), p.clone());
        }
        let state_name = tp
            .body
            .iter()
            .find_map(|s| match s {
                TStmt::Let { name, expr } => match &expr.e {
                    TExpr::Ident(src) if *src == state_port => Some(name.clone()),
                    _ => None,
                },
                _ => None,
            })
            .ok_or_else(|| {
                format!("revscale: `{name}` has no `var v = {state_port}` state thread")
            })?;
        aliases.insert(state_name.clone(), state_port.clone());

        let mut ops = Vec::new();
        for stmt in &tp.body {
            match stmt {
                TStmt::Let { name, expr } => {
                    if let TExpr::Ident(src) = &expr.e {
                        let target = aliases.get(src).cloned().unwrap_or_else(|| src.clone());
                        if ports.contains(&target) {
                            aliases.insert(name.clone(), target);
                        }
                    }
                }
                TStmt::Assign { name, op, expr } => {
                    if name != &state_name {
                        continue;
                    }
                    if !matches!(op, AssignOp::Xor) {
                        continue;
                    }
                    let Some(pi) = (match &expr.e {
                        TExpr::Ident(src) => aliases.get(src).cloned().or_else(|| Some(src.clone())),
                        _ => None,
                    })
                    .and_then(|t| ports.iter().position(|p| p == &t))
                    else {
                        continue;
                    };
                    if pi == 0 {
                        continue;
                    }
                    ops.push(pi);
                }
                _ => {}
            }
        }
        if ops.is_empty() {
            continue;
        }

        // Verify: expanding the schedule to gates at the model width must
        // reproduce the exact CNOT netlist `rev_emit --tensor` emitted.
        let netlist_cnot = verify_against_netlist(ck, name, lanes, bits, &offsets, &ops)?;

        return Ok(Schedule {
            name: name.clone(),
            lanes,
            ports,
            ops,
            bits,
            netlist_cnot,
        });
    }
    Err(match only {
        Some(name) => format!(
            "revscale: `{name}` is not a supported tensor `rev fn` (xor-coupling class)"
        ),
        None => "revscale: no supported tensor `rev fn` found (needs a `v ^= <ctx alias>` body)"
            .into(),
    })
}

/// Expand the schedule to the emitted gate list and compare it, gate for
/// gate, with `rev_emit --tensor`'s netlist. Returns the CNOT count.
fn verify_against_netlist(
    ck: &Checked,
    name: &str,
    lanes: usize,
    bits: usize,
    offsets: &[usize],
    ops: &[usize],
) -> Result<usize, String> {
    let nets = crate::rev_emit::tensor_netlists(ck);
    let Some(n) = nets.iter().find(|n| n["name"].as_str() == Some(name)) else {
        return Err(format!("revscale: netlist for `{name}` missing"));
    };
    let Some(ir) = n["gates_ir"].as_array() else {
        return Err(format!("revscale: netlist for `{name}` has no gates"));
    };
    let dst_base = offsets[0];
    let mut i = 0usize;
    for &pi in ops {
        for lane in 0..lanes {
            for bit in 0..bits {
                let t = dst_base + lane * bits + bit;
                let c = offsets[pi] + lane * bits + bit;
                let Some(g) = ir.get(i) else {
                    return Err(format!("revscale: netlist for `{name}` is shorter than the schedule"));
                };
                let arr = g.as_array().cloned().unwrap_or_default();
                let ok = arr.first().and_then(|v| v.as_str()) == Some("c")
                    && arr.get(1).and_then(|v| v.as_u64()) == Some(c as u64)
                    && arr.get(2).and_then(|v| v.as_u64()) == Some(t as u64);
                if !ok {
                    return Err(format!(
                        "revscale: schedule for `{name}` diverges from the emitted netlist at gate {i}"
                    ));
                }
                i += 1;
            }
        }
    }
    if i != ir.len() {
        return Err(format!(
            "revscale: schedule for `{name}` covers {i} gates, netlist has {}",
            ir.len()
        ));
    }
    Ok(i)
}

#[inline]
fn xorshift(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

fn seed(n: usize, seed: u64) -> Vec<u32> {
    let mut s = seed | 1;
    let mut v = Vec::with_capacity(n);
    for _ in 0..n {
        v.push(xorshift(&mut s) as u32);
    }
    v
}

struct TapeResult {
    recovered: bool,
    forward_s: f64,
    inverse_s: f64,
    digest: Option<String>,
    #[allow(dead_code)]
    state_bytes: usize,
    #[allow(dead_code)]
    gpu: bool,
    gpu_matches_cpu: bool,
}

/// Run the whole forward chain on the GPU (Metal): one dispatch, one
/// thread per lane, the masks resident in shared memory. The inverse is
/// the CPU's job — that is the point of the split. Returns the GPU wall
/// time and leaves `state` holding the forward result.
#[cfg(target_os = "macos")]
fn gpu_forward(state: &mut [u32], masks: &[u32], n_ops: usize, steps: usize) -> Result<f64, String> {
    use metal::{CompileOptions, MTLResourceOptions, MTLSize};
    let device =
        metal::Device::system_default().ok_or("revscale: no Metal device on this host")?;
    let src = r#"
#include <metal_stdlib>
using namespace metal;
kernel void xor_chain(device uint *state [[buffer(0)]],
                      device const uint *masks [[buffer(1)]],
                      constant uint &n [[buffer(2)]],
                      constant uint &steps [[buffer(3)]],
                      constant uint &ops [[buffer(4)]],
                      uint gid [[thread_position_in_grid]]) {
    if (gid >= n) return;
    uint s = state[gid];
    for (uint t = 0; t < steps; ++t) {
        for (uint k = 0; k < ops; ++k) {
            s ^= masks[k * n + gid];
        }
    }
    state[gid] = s;
}
"#;
    let lib = device
        .new_library_with_source(src, &CompileOptions::new())
        .map_err(|e| format!("revscale: MSL compile: {e}"))?;
    let func = lib
        .get_function("xor_chain", None)
        .map_err(|e| format!("revscale: MSL function: {e}"))?;
    let pipe = device
        .new_compute_pipeline_state_with_function(&func)
        .map_err(|e| format!("revscale: pipeline: {e}"))?;
    let queue = device.new_command_queue();
    let n = state.len();
    let opt = MTLResourceOptions::StorageModeShared;
    let state_buf = device.new_buffer_with_data(state.as_ptr() as *const c_void, (n * 4) as u64, opt);
    let masks_buf =
        device.new_buffer_with_data(masks.as_ptr() as *const c_void, (masks.len() * 4) as u64, opt);
    let nv = n as u32;
    let sv = steps as u32;
    let ov = n_ops as u32;
    let n_buf = device.new_buffer_with_data(&nv as *const u32 as *const c_void, 4, opt);
    let s_buf = device.new_buffer_with_data(&sv as *const u32 as *const c_void, 4, opt);
    let o_buf = device.new_buffer_with_data(&ov as *const u32 as *const c_void, 4, opt);

    let t0 = Instant::now();
    let cb = queue.new_command_buffer();
    let enc = cb.new_compute_command_encoder();
    enc.set_compute_pipeline_state(&pipe);
    enc.set_buffer(0, Some(&state_buf), 0);
    enc.set_buffer(1, Some(&masks_buf), 0);
    enc.set_buffer(2, Some(&n_buf), 0);
    enc.set_buffer(3, Some(&s_buf), 0);
    enc.set_buffer(4, Some(&o_buf), 0);
    let tg = (pipe.max_total_threads_per_threadgroup() as u64).min(n as u64).max(1);
    enc.dispatch_threads(MTLSize::new(n as u64, 1, 1), MTLSize::new(tg, 1, 1));
    enc.end_encoding();
    cb.commit();
    cb.wait_until_completed();
    let secs = t0.elapsed().as_secs_f64();

    unsafe {
        std::ptr::copy_nonoverlapping(
            state_buf.contents() as *const u32,
            state.as_mut_ptr(),
            n,
        );
    }
    Ok(secs)
}

#[cfg(not(target_os = "macos"))]
fn gpu_forward(_state: &mut [u32], _masks: &[u32], _n_ops: usize, _steps: usize) -> Result<f64, String> {
    Err("revscale: GPU forward is macOS/Metal only".into())
}

fn run_tape_gpu(
    s: &Schedule,
    lanes: usize,
    steps: usize,
    seed0: u64,
    threads: usize,
) -> Result<TapeResult, String> {
    let mut s0 = seed0;
    let state0 = seed(lanes, xorshift(&mut s0));
    let mut ctx: Vec<Vec<u32>> = Vec::with_capacity(s.ports.len());
    for _ in 0..s.ports.len() {
        ctx.push(seed(lanes, xorshift(&mut s0)));
    }
    let init = state0.clone();
    let state_bytes = lanes * 4;

    // CPU reference forward for the bit-exactness check.
    let mut cpu = init.clone();
    forward_slice(&mut cpu, &ctx, &s.ops, 0, steps);

    // GPU forward over the same schedule.
    let mut state = init.clone();
    let mut masks: Vec<u32> = Vec::with_capacity(s.ops.len() * lanes);
    for &pi in &s.ops {
        masks.extend_from_slice(&ctx[pi]);
    }
    let gpu_s = gpu_forward(&mut state, &masks, s.ops.len(), steps)?;
    let gpu_matches_cpu = state == cpu;

    // CPU inverse from the GPU's forward state — the inverse is the
    // reversed schedule, split across threads exactly like the CPU path.
    let t1 = Instant::now();
    let par = threads > 1 && lanes >= threads * 4096;
    if par {
        let chunk = (lanes + threads - 1) / threads;
        std::thread::scope(|scope| {
            for (ci, st) in state.chunks_mut(chunk).enumerate() {
                let ctxr = &ctx;
                let ops = &s.ops;
                scope.spawn(move || inverse_slice(st, ctxr, ops, ci * chunk, steps));
            }
        });
    } else {
        inverse_slice(&mut state, &ctx, &s.ops, 0, steps);
    }
    let inverse_s = t1.elapsed().as_secs_f64();

    Ok(TapeResult {
        recovered: state == init,
        forward_s: gpu_s,
        inverse_s,
        digest: None,
        state_bytes,
        gpu: true,
        gpu_matches_cpu,
    })
}

fn forward_slice(st: &mut [u32], ctx: &[Vec<u32>], ops: &[usize], lo: usize, steps: usize) {
    for _ in 0..steps {
        for &pi in ops {
            let src = &ctx[pi][lo..lo + st.len()];
            for i in 0..st.len() {
                st[i] ^= src[i];
            }
        }
    }
}

fn inverse_slice(st: &mut [u32], ctx: &[Vec<u32>], ops: &[usize], lo: usize, steps: usize) {
    for _ in 0..steps {
        for &pi in ops.iter().rev() {
            let src = &ctx[pi][lo..lo + st.len()];
            for i in 0..st.len() {
                st[i] ^= src[i];
            }
        }
    }
}

fn run_tape(
    s: &Schedule,
    lanes: usize,
    steps: usize,
    seed0: u64,
    stream: bool,
    threads: usize,
) -> TapeResult {
    let mut s0 = seed0;
    let mut state = seed(lanes, xorshift(&mut s0));
    let mut ctx: Vec<Vec<u32>> = Vec::with_capacity(s.ports.len());
    for _ in 0..s.ports.len() {
        ctx.push(seed(lanes, xorshift(&mut s0)));
    }
    let init = state.clone();
    let state_bytes = lanes * 4;

    // Intra-tape lane parallelism: lanes are independent, so a wide run
    // splits its lane range across threads with no communication. The
    // streaming digest needs the whole step resident in order, so it
    // takes the sequential path.
    let par = threads > 1 && !stream && lanes >= threads * 4096;
    let chunk = if par {
        (lanes + threads - 1) / threads
    } else {
        lanes
    };
    let ops = &s.ops;

    let mut hasher = if stream { Some(Sha256::new()) } else { None };
    let t0 = Instant::now();
    if stream {
        for _ in 0..steps {
            forward_slice(&mut state, &ctx, ops, 0, 1);
            let bytes: &[u8] = unsafe {
                std::slice::from_raw_parts(state.as_ptr() as *const u8, state.len() * 4)
            };
            hasher.as_mut().unwrap().update(bytes);
        }
    } else if par {
        std::thread::scope(|scope| {
            for (ci, st) in state.chunks_mut(chunk).enumerate() {
                let ctxr = &ctx;
                scope.spawn(move || forward_slice(st, ctxr, ops, ci * chunk, steps));
            }
        });
    } else {
        forward_slice(&mut state, &ctx, ops, 0, steps);
    }
    let forward_s = t0.elapsed().as_secs_f64();

    let t1 = Instant::now();
    if par {
        std::thread::scope(|scope| {
            for (ci, st) in state.chunks_mut(chunk).enumerate() {
                let ctxr = &ctx;
                scope.spawn(move || inverse_slice(st, ctxr, ops, ci * chunk, steps));
            }
        });
    } else {
        inverse_slice(&mut state, &ctx, ops, 0, steps);
    }
    let inverse_s = t1.elapsed().as_secs_f64();

    let recovered = state == init;
    let digest = hasher.map(|h| {
        h.finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    });
    TapeResult {
        recovered,
        forward_s,
        inverse_s,
        digest,
        state_bytes,
        gpu: false,
        gpu_matches_cpu: true,
    }
}

/// A float MD baseline: a 1-D chain of masses and springs, velocity
/// Verlet in f64, forward then backward. Exact in real arithmetic; the
/// residual is the float error the reversible rung does not have.
fn float_baseline(n: usize, steps: usize, dt: f64) -> (f64, f64) {
    let n = n.max(2);
    let mut x = vec![0.0f64; n];
    let mut v = vec![0.0f64; n];
    let mut f = vec![0.0f64; n];
    for i in 0..n {
        x[i] = (i as f64) * 0.01 + 0.001 * (i as f64).sin();
        v[i] = 0.001 * (i as f64).cos();
    }
    let x0 = x.clone();
    let accel = |x: &[f64], f: &mut [f64]| {
        for i in 0..n {
            let mut a = 0.0;
            if i > 0 {
                a += x[i - 1] - x[i];
            }
            if i + 1 < n {
                a += x[i + 1] - x[i];
            }
            a -= 0.01 * x[i];
            f[i] = a;
        }
    };
    let t0 = Instant::now();
    for _ in 0..steps {
        for i in 0..n {
            v[i] += 0.5 * dt * f[i];
        }
        for i in 0..n {
            x[i] += dt * v[i];
        }
        accel(&x, &mut f);
        for i in 0..n {
            v[i] += 0.5 * dt * f[i];
        }
    }
    for val in v.iter_mut() {
        *val = -*val;
    }
    for _ in 0..steps {
        for i in 0..n {
            v[i] += 0.5 * dt * f[i];
        }
        for i in 0..n {
            x[i] += dt * v[i];
        }
        accel(&x, &mut f);
        for i in 0..n {
            v[i] += 0.5 * dt * f[i];
        }
    }
    let secs = t0.elapsed().as_secs_f64();
    let mut max = 0.0f64;
    for i in 0..n {
        max = max.max((x[i] - x0[i]).abs());
    }
    (max, secs)
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!(
            "usage: coyote-apple revscale <file.cy> [--fn name] [--lanes N] [--steps N] [--tapes N] [--threads N] [--stream] [--naive] [--baseline] [--json]"
        );
        return Err(2);
    };
    let opt = |flag: &str| -> Option<&String> {
        args.windows(2).find(|w| w[0] == flag).map(|w| &w[1])
    };
    let json_out = args.iter().any(|a| a == "--json");
    let stream = args.iter().any(|a| a == "--stream");
    let naive = args.iter().any(|a| a == "--naive");
    let baseline = args.iter().any(|a| a == "--baseline");
    let gpu = args.iter().any(|a| a == "--gpu");
    let steps: usize = opt("--steps").and_then(|s| s.parse().ok()).unwrap_or(1000);
    let tapes: usize = opt("--tapes")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
        .max(1);
    let lanes_override: Option<usize> =
        opt("--lanes").and_then(|s| s.parse().ok()).filter(|&n| n > 0);
    let threads: usize = match opt("--threads").and_then(|s| s.parse::<usize>().ok()) {
        Some(n) => n.max(1),
        None if gpu => std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(8),
        None => 1,
    };
    let only = opt("--fn").map(|s| s.as_str());

    let r = (|| -> Result<(), String> {
        let (_src, ast) =
            coyote::parser::parse_file(Path::new(file)).map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let s = extract(&ck, only)?;
        let lanes = lanes_override.unwrap_or(s.lanes);
        if gpu && stream {
            return Err("revscale: --gpu and --stream are different paths; run them separately".into());
        }

        let t_wall = Instant::now();
        let mut results: Vec<TapeResult> = Vec::new();
        if gpu {
            // Forward on Metal, inverse on the CPU. The GPU result is
            // checked against a CPU forward of the same schedule before
            // the inverse runs, so the accelerator can never silently
            // diverge from the emitted circuit.
            for ti in 0..tapes {
                let seed = 0x9E37_79B9_7F4A_7C15u64 ^ ((ti as u64 + 1) * 0x1000_0001);
                results.push(run_tape_gpu(&s, lanes, steps, seed, threads)?);
            }
        } else if tapes == 1 {
            results.push(run_tape(
                &s,
                lanes,
                steps,
                0x9E37_79B9_7F4A_7C15,
                stream,
                threads,
            ));
        } else {
            std::thread::scope(|scope| {
                let handles: Vec<_> = (0..tapes)
                    .map(|ti| {
                        let sr = &s;
                        let seed = 0x9E37_79B9_7F4A_7C15u64 ^ ((ti as u64 + 1) * 0x1000_0001);
                        scope.spawn(move || {
                            run_tape(sr, lanes, steps, seed, stream, threads)
                        })
                    })
                    .collect();
                for h in handles {
                    results.push(h.join().unwrap());
                }
            });
        }
        let wall = t_wall.elapsed().as_secs_f64();

        let recovered = results.iter().all(|r| r.recovered);
        let fwd = results.iter().map(|r| r.forward_s).fold(0.0f64, f64::max);
        let inv = results.iter().map(|r| r.inverse_s).fold(0.0f64, f64::max);
        let ratio = if fwd > 0.0 { inv / fwd } else { 0.0 };
        let element_xors = (s.ops.len() as u128) * (lanes as u128) * (steps as u128) * (tapes as u128);
        let throughput = if wall > 0.0 {
            element_xors as f64 / wall
        } else {
            0.0
        };
        let gates_per_step = s.ops.len() * lanes * s.bits;
        let state_bytes = lanes * 4;
        let digest = results.first().and_then(|r| r.digest.clone());

        let (baseline_max, baseline_s) = if baseline {
            float_baseline(lanes.min(4096), steps, 0.001)
        } else {
            (0.0, 0.0)
        };

        if json_out {
            let v = json!({
                "file": file,
                "mode": "revscale",
                "function": s.name,
                "lanes": lanes,
                "model_lanes": s.lanes,
                "steps": steps,
                "tapes": tapes,
                "threads": threads,
                "masks": s.ops.len(),
                "bits_per_elem": s.bits,
                "gates_per_step": gates_per_step,
                "model_netlist_cnot": s.netlist_cnot,
                "schedule_matches_netlist": true,
                "state_bytes": state_bytes,
                "naive_tape_bytes": state_bytes.saturating_mul(steps),
                "element_xors": element_xors as f64,
                "throughput_elem_xors_per_s": throughput,
                "forward_s": fwd,
                "inverse_s": inv,
                "inverse_forward_ratio": ratio,
                "streaming": stream,
                "stream_digest": digest,
                "gpu": gpu,
                "gpu_matches_cpu": results.iter().all(|r| r.gpu_matches_cpu),
                "tapes_recovered": results.iter().filter(|r| r.recovered).count(),
                "recovered": recovered,
                "baseline": if baseline {
                    json!({"model": "velocity Verlet, f64", "max_delta": baseline_max, "seconds": baseline_s})
                } else { Value::Null },
                "verdict": if recovered { "pass" } else { "fail" },
            });
            println!("{}", serde_json::to_string(&v).unwrap());
        } else {
            println!("revscale — {file}  [{}]", s.name);
            println!(
                "  lanes {} × steps {} × tapes {} × threads {}  ·  {} masks/step  ·  {:.3e} element-xors",
                lanes, steps, tapes, threads, s.ops.len(), element_xors as f64
            );
            println!(
                "  schedule ≡ netlist: {} CNOT at the {}-lane model width  ·  {} CNOT/step at {} lanes",
                s.netlist_cnot, s.lanes, gates_per_step, lanes
            );
            println!(
                "  state {state_bytes} B  ·  naive tape {} B  ·  live state independent of --steps",
                state_bytes.saturating_mul(steps)
            );
            println!(
                "  forward {:.3}s  ·  inverse {:.3}s  ·  ratio {:.2}×  ·  {:.3e} elem-xors/s",
                fwd, inv, ratio, throughput
            );
            if stream {
                if let Some(d) = &digest {
                    println!("  streaming sha256  {d}");
                }
            }
            if gpu {
                println!(
                    "  gpu forward (Metal) matches CPU: {}",
                    if results.iter().all(|r| r.gpu_matches_cpu) {
                        "yes"
                    } else {
                        "NO"
                    }
                );
            }
            if baseline {
                println!(
                    "  float MD baseline  velocity Verlet f64  ·  residual max|Δ| {:.3e}  ·  {:.3}s",
                    baseline_max, baseline_s
                );
            }
            println!(
                "  recovered {}/{} tapes bit-exact",
                results.iter().filter(|r| r.recovered).count(),
                tapes
            );
            println!(
                "{}",
                if recovered {
                    "✓ pass — the emitted circuit recovers every tape with bounded memory"
                } else {
                    "✗ fail — a tape did not recover"
                }
            );
            let _ = naive; // reported implicitly as `naive tape` above
        }
        if recovered {
            Ok(())
        } else {
            Err("revscale failed".into())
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

    fn checked(src: &str) -> Checked {
        let ast = coyote::parser::parse(src).expect("parse");
        coyote::typeck::check_all(&ast).expect("typecheck")
    }

    #[test]
    fn schedule_matches_netlist_and_recovers() {
        let ck = checked(
            r#"
            rev fn coupler(st: f16[4], k: f16[4], n: f16[4]) -> f16[4] {
                var v = st;
                let a = k;
                v ^= a;
                v ^= n;
                v ^= a;
                v
            }
            host fn main() -> i64 { return 0; }
            "#,
        );
        let s = extract(&ck, None).unwrap();
        assert_eq!(s.lanes, 4);
        assert_eq!(s.ops.len(), 3);
        // 3 masks × 4 lanes × 32 bits
        assert_eq!(s.netlist_cnot, 3 * 4 * 32);
        let r = run_tape(&s, 4, 64, 7, true, 1);
        assert!(r.recovered);
        assert!(r.digest.is_some());
        assert_eq!(r.state_bytes, 16);
    }

    #[test]
    fn float_baseline_drifts() {
        let (d, _s) = float_baseline(64, 500, 0.001);
        assert!(d > 0.0, "float MD should not recover exactly");
    }
}
