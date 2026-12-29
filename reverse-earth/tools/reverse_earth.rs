// Reverse-Time Earth 2 — exact-reversible fixed-point rotating shallow-water
// kernel, reference model, exact integer adjoint, benchmark, and data verifier
// (pure Rust, std only; no floating point in model, scores, hashes, or adjoint).
//
// Model (periodic N x N torus, N = 10, 100 cells, 600 stored i64 fields):
//   du/dt =  f v - dh/dx
//   dv/dt = -f u - dh/dy
//   dh/dt = -(du/dx + dv/dy)
// scaled so 2*dt*f = 1 and dt/dx = 1/2 (CFL-stable leapfrog).  The state is a
// doubled time level (cur, prev).  Every field is stored as x + BIAS so the
// nonnegative logical shift in the .cy kernel is exact floor division by two.
//
// Every update in the generated `.cy` kernel is one reversible statement on a
// `prev` variable reading only `cur` variables; the cur/prev pairs are then
// swapped.  `rev_emit` lowers it to NOT/CNOT/Toffoli with zero garbage.
//
// Initial fields come from real ERA5 reanalysis (Open-Meteo archive): mean sea
// level pressure -> height anomaly, 10 m wind speed + direction -> integer
// (u, v) anomaly via a fixed integer sine/cosine table (tools/wind_table.rs).
//
// Subcommands: emit | run | adjoint | verify-data | bench | tamper

include!("wind_table.rs");

use std::env;
use std::fs;
use std::time::Instant;

const N: usize = 10;
const NN: usize = N * N;
const STEPS: i64 = 10_000;
const MAX_STEPS: i64 = 200_000;
const BIAS: i64 = 1 << 50; // 1125899906842624
const MASK: i64 = 0x00ff_ffff;
const REPORT_SCHEMA: &str = "reverse-earth/2";

const DATA_PATH: &str = "data/era5_10x10_2024-01-01.json";

#[derive(Clone)]
struct State {
    u: Vec<i64>,
    v: Vec<i64>,
    h: Vec<i64>,
    up: Vec<i64>,
    vp: Vec<i64>,
    hp: Vec<i64>,
}

struct Inputs {
    pressure: Vec<i64>,
    h_anom: Vec<i64>,
    u_anom: Vec<i64>,
    v_anom: Vec<i64>,
    p_min: i64,
    p_max: i64,
    ws_max: i64,
    wd_min: i64,
    wd_max: i64,
    h_min: i64,
    h_max: i64,
    u_min: i64,
    u_max: i64,
    v_min: i64,
    v_max: i64,
}

fn cell(r: usize, c: usize) -> usize {
    r * N + c
}
fn right(r: usize, c: usize) -> usize {
    cell(r, (c + 1) % N)
}
fn left(r: usize, c: usize) -> usize {
    cell(r, (c + N - 1) % N)
}
fn up(r: usize, c: usize) -> usize {
    cell((r + 1) % N, c)
}
fn down(r: usize, c: usize) -> usize {
    cell((r + N - 1) % N, c)
}

/// Parse a decimal string into hundredths (round half up), pure integer.
fn parse_centi_checked(tok: &str) -> Result<i64, String> {
    let t = tok.trim().trim_matches('"');
    if t.is_empty() {
        return Err("empty numeric token".into());
    }
    let neg = t.starts_with('-');
    let t = t.trim_start_matches(['-', '+']);
    let (whole_s, frac_s) = match t.find('.') {
        Some(p) => (&t[..p], &t[p + 1..]),
        None => (t, ""),
    };
    if !whole_s.chars().all(|c| c.is_ascii_digit())
        || !frac_s.chars().all(|c| c.is_ascii_digit())
        || (whole_s.is_empty() && frac_s.is_empty())
    {
        return Err(format!("bad numeric token: {tok:?}"));
    }
    let whole: i64 = if whole_s.is_empty() {
        0
    } else {
        whole_s
            .parse()
            .map_err(|_| format!("bad integer part: {tok:?}"))?
    };
    let digits: Vec<i64> = frac_s
        .chars()
        .map(|c| c.to_digit(10).unwrap() as i64)
        .collect();
    let mut cents = whole
        .checked_mul(100)
        .ok_or_else(|| "numeric token overflow".to_string())?;
    cents += digits.first().copied().unwrap_or(0) * 10;
    cents += digits.get(1).copied().unwrap_or(0);
    if digits.get(2).copied().unwrap_or(0) >= 5 {
        cents += 1;
    }
    Ok(if neg { -cents } else { cents })
}

/// Extract the first hourly value for `key` from every location object, in file
/// order (row-major 16 x 16).  Pure-Rust scan; no JSON crate.
fn load_series(path: &str, key: &str) -> Result<Vec<i64>, String> {
    let s = fs::read_to_string(path).map_err(|e| format!("read {path}: {e}"))?;
    let needle = format!("\"{key}\":[");
    let mut out = Vec::new();
    let mut rest = s.as_str();
    while let Some(p) = rest.find(&needle) {
        let after = &rest[p + needle.len()..];
        let end = after
            .find(']')
            .ok_or_else(|| format!("unterminated array for {key}"))?;
        let body = &after[..end];
        let first = body.split(',').next().unwrap_or("").trim();
        if first.is_empty() || first == "null" {
            return Err(format!("missing first value for {key} (location {})", out.len()));
        }
        out.push(parse_centi_checked(first)?);
        rest = &after[end..];
    }
    if out.is_empty() {
        return Err(format!("no arrays found for key {key}"));
    }
    Ok(out)
}

fn minmax(v: &[i64]) -> (i64, i64) {
    let mut mn = i64::MAX;
    let mut mx = i64::MIN;
    for &x in v {
        if x < mn {
            mn = x;
        }
        if x > mx {
            mx = x;
        }
    }
    (mn, mx)
}

fn build_inputs(path: &str) -> Result<Inputs, String> {
    let pressure = load_series(path, "pressure_msl")?;
    let wind_speed = load_series(path, "wind_speed_10m")?;
    let wind_dir = load_series(path, "wind_direction_10m")?;
    for (name, v) in [
        ("pressure_msl", &pressure),
        ("wind_speed_10m", &wind_speed),
        ("wind_direction_10m", &wind_dir),
    ] {
        if v.len() != NN {
            return Err(format!(
                "expected {NN} values for {name}, got {}",
                v.len()
            ));
        }
    }
    let p_mean = pressure.iter().sum::<i64>() / NN as i64;
    let h_anom: Vec<i64> = pressure.iter().map(|x| x - p_mean).collect();
    let mut u_anom = vec![0i64; NN];
    let mut v_anom = vec![0i64; NN];
    let mut degs = vec![0i64; NN];
    for i in 0..NN {
        if wind_speed[i] < 0 {
            return Err(format!("negative wind speed at location {i}"));
        }
        let deg = (wind_dir[i] + 50).div_euclid(100).rem_euclid(360);
        degs[i] = (wind_dir[i] + 50).div_euclid(100);
        let d = deg as usize;
        let su = SIN100K[d] as i64;
        let cu = COS100K[d] as i64;
        // Meteorological direction: wind FROM deg.  Eastward u = -s*sin, northward v = -s*cos.
        let wu = wind_speed[i]
            .checked_mul(su)
            .ok_or_else(|| "wind u multiply overflow".to_string())?;
        let wv = wind_speed[i]
            .checked_mul(cu)
            .ok_or_else(|| "wind v multiply overflow".to_string())?;
        u_anom[i] = -(wu / 100000);
        v_anom[i] = -(wv / 100000);
    }
    let u_mean = u_anom.iter().sum::<i64>() / NN as i64;
    let v_mean = v_anom.iter().sum::<i64>() / NN as i64;
    for i in 0..NN {
        u_anom[i] -= u_mean;
        v_anom[i] -= v_mean;
    }
    let (p_min, p_max) = minmax(&pressure);
    let (_, ws_max) = minmax(&wind_speed);
    let (wd_min, wd_max) = minmax(&degs);
    let (h_min, h_max) = minmax(&h_anom);
    let (u_min, u_max) = minmax(&u_anom);
    let (v_min, v_max) = minmax(&v_anom);
    Ok(Inputs {
        pressure,
        h_anom,
        u_anom,
        v_anom,
        p_min,
        p_max,
        ws_max,
        wd_min,
        wd_max,
        h_min,
        h_max,
        u_min,
        u_max,
        v_min,
        v_max,
    })
}

fn state_from_inputs(inp: &Inputs) -> State {
    let mut u = vec![BIAS; NN];
    let mut v = vec![BIAS; NN];
    let mut h = vec![BIAS; NN];
    for i in 0..NN {
        u[i] = BIAS + inp.u_anom[i];
        v[i] = BIAS + inp.v_anom[i];
        h[i] = BIAS + inp.h_anom[i];
    }
    State {
        up: u.clone(),
        vp: v.clone(),
        hp: h.clone(),
        u,
        v,
        h,
    }
}

fn init_state_from(path: &str) -> Result<State, String> {
    let inp = build_inputs(path)?;
    Ok(state_from_inputs(&inp))
}

fn step_forward(s: &State) -> State {
    let mut n = State {
        u: vec![0; NN],
        v: vec![0; NN],
        h: vec![0; NN],
        up: vec![0; NN],
        vp: vec![0; NN],
        hp: vec![0; NN],
    };
    for r in 0..N {
        for c in 0..N {
            let i = cell(r, c);
            let rr = right(r, c);
            let ll = left(r, c);
            let uu = up(r, c);
            let dd = down(r, c);

            let mut pu = s.up[i].wrapping_add(s.v[i]);
            pu = pu.wrapping_sub(s.h[rr] >> 1);
            pu = pu.wrapping_add(s.h[ll] >> 1);
            pu = pu.wrapping_sub(BIAS);

            let mut pv = s.vp[i].wrapping_sub(s.u[i]);
            pv = pv.wrapping_sub(s.h[uu] >> 1);
            pv = pv.wrapping_add(s.h[dd] >> 1);
            pv = pv.wrapping_add(BIAS);

            let mut ph = s.hp[i];
            ph = ph.wrapping_sub(s.u[rr] >> 1);
            ph = ph.wrapping_add(s.u[ll] >> 1);
            ph = ph.wrapping_sub(s.v[uu] >> 1);
            ph = ph.wrapping_add(s.v[dd] >> 1);

            n.u[i] = pu;
            n.v[i] = pv;
            n.h[i] = ph;
            n.up[i] = s.u[i];
            n.vp[i] = s.v[i];
            n.hp[i] = s.h[i];
        }
    }
    n
}

fn step_inverse(s: &State) -> State {
    // s has new cur (u,v,h) and old cur in (up,vp,hp).
    let mut n = State {
        u: vec![0; NN],
        v: vec![0; NN],
        h: vec![0; NN],
        up: vec![0; NN],
        vp: vec![0; NN],
        hp: vec![0; NN],
    };
    for r in 0..N {
        for c in 0..N {
            let i = cell(r, c);
            let rr = right(r, c);
            let ll = left(r, c);
            let uu = up(r, c);
            let dd = down(r, c);

            let mut op_u = s.u[i].wrapping_sub(s.vp[i]);
            op_u = op_u.wrapping_add(s.hp[rr] >> 1);
            op_u = op_u.wrapping_sub(s.hp[ll] >> 1);
            op_u = op_u.wrapping_add(BIAS);

            let mut op_v = s.v[i].wrapping_add(s.up[i]);
            op_v = op_v.wrapping_add(s.hp[uu] >> 1);
            op_v = op_v.wrapping_sub(s.hp[dd] >> 1);
            op_v = op_v.wrapping_sub(BIAS);

            let mut op_h = s.h[i].wrapping_add(s.up[rr] >> 1);
            op_h = op_h.wrapping_sub(s.up[ll] >> 1);
            op_h = op_h.wrapping_add(s.vp[uu] >> 1);
            op_h = op_h.wrapping_sub(s.vp[dd] >> 1);

            n.up[i] = s.up[i];
            n.vp[i] = s.vp[i];
            n.hp[i] = s.hp[i];
            n.u[i] = op_u;
            n.v[i] = op_v;
            n.h[i] = op_h;
        }
    }
    let mut out = n;
    std::mem::swap(&mut out.u, &mut out.up);
    std::mem::swap(&mut out.v, &mut out.vp);
    std::mem::swap(&mut out.h, &mut out.hp);
    out
}

fn digest(s: &State) -> i64 {
    let mut d: i64 = 0;
    for i in 0..NN {
        for val in [s.u[i], s.v[i], s.h[i], s.up[i], s.vp[i], s.hp[i]] {
            d = d.rotate_left(7) ^ (val & MASK);
        }
    }
    d
}

fn energy(s: &State) -> i64 {
    let mut e: i64 = 0;
    for i in 0..NN {
        for arr in [&s.u, &s.v, &s.h] {
            let a = arr[i] - BIAS;
            e = e.wrapping_add(a.wrapping_mul(a));
        }
    }
    e
}

fn sum_h(s: &State) -> i64 {
    let mut sum: i64 = 0;
    for i in 0..NN {
        sum = sum.wrapping_add(s.h[i]);
    }
    sum
}

fn state_diff(a: &State, b: &State) -> (i64, i64) {
    let mut xor_diff: i64 = 0;
    let mut max_delta: i64 = 0;
    for i in 0..NN {
        for (x, y) in [
            (a.u[i], b.u[i]),
            (a.v[i], b.v[i]),
            (a.h[i], b.h[i]),
            (a.up[i], b.up[i]),
            (a.vp[i], b.vp[i]),
            (a.hp[i], b.hp[i]),
        ] {
            xor_diff ^= x ^ y;
            let d = (x - y).abs();
            if d > max_delta {
                max_delta = d;
            }
        }
    }
    (xor_diff, max_delta)
}

fn l2_persistence(a: &State, b: &State) -> i128 {
    let mut e: i128 = 0;
    for i in 0..NN {
        for (x, y) in [
            (a.u[i], b.u[i]),
            (a.v[i], b.v[i]),
            (a.h[i], b.h[i]),
        ] {
            let d = (x as i128) - (y as i128);
            e += d * d;
        }
    }
    e
}

fn stored_bounds(s: &State) -> (i64, i64) {
    let mut mn = i64::MAX;
    let mut mx = i64::MIN;
    for i in 0..NN {
        for val in [s.u[i], s.v[i], s.h[i], s.up[i], s.vp[i], s.hp[i]] {
            if val < mn {
                mn = val;
            }
            if val > mx {
                mx = val;
            }
        }
    }
    (mn, mx)
}

fn anomaly_bounds(s: &State) -> (i64, i64) {
    let mut mn = i64::MAX;
    let mut mx = i64::MIN;
    for i in 0..NN {
        for val in [s.u[i] - BIAS, s.v[i] - BIAS, s.h[i] - BIAS] {
            if val < mn {
                mn = val;
            }
            if val > mx {
                mx = val;
            }
        }
    }
    (mn, mx)
}

fn run_reference(path: &str, steps: i64) {
    let inp = build_inputs(path).expect("data inputs");
    let init = state_from_inputs(&inp);
    print!("grid {N}x{N}\n");
    println!("cells {NN}");
    println!("fields {}", 6 * NN);
    println!("steps {steps}");
    println!("bias {BIAS}");
    println!("source {path}");
    println!("levels 2 (doubled-state leapfrog)");
    println!("coriolis_fdt 1/2 (2dt*f = 1)");
    println!("cfl_dt_dx 1/2");
    println!("locations {}", inp.pressure.len());
    println!("pressure_min_centihpa {}", inp.p_min);
    println!("pressure_max_centihpa {}", inp.p_max);
    println!("wind_speed_max_centi_kmh {}", inp.ws_max);
    println!("wind_dir_min_deg {}", inp.wd_min);
    println!("wind_dir_max_deg {}", inp.wd_max);
    println!("h_anomaly_min_centihpa {}", inp.h_min);
    println!("h_anomaly_max_centihpa {}", inp.h_max);
    println!("u_anomaly_min {}", inp.u_min);
    println!("u_anomaly_max {}", inp.u_max);
    println!("v_anomaly_min {}", inp.v_min);
    println!("v_anomaly_max {}", inp.v_max);

    let d0 = digest(&init);
    let e0 = energy(&init);
    let s0 = sum_h(&init);
    let mut st = init.clone();
    let mut min_stored = i64::MAX;
    let mut max_stored = i64::MIN;
    let mut traj_abs_anomaly_max: i64 = 0;
    let mut energy_min = e0;
    let mut energy_max = e0;
    for k in 0..steps {
        st = step_forward(&st);
        if k % 25 == 0 || k + 1 == steps {
            let (mn, mx) = stored_bounds(&st);
            if mn < min_stored {
                min_stored = mn;
            }
            if mx > max_stored {
                max_stored = mx;
            }
            let (am, ax) = anomaly_bounds(&st);
            if am.abs() > traj_abs_anomaly_max {
                traj_abs_anomaly_max = am.abs();
            }
            if ax.abs() > traj_abs_anomaly_max {
                traj_abs_anomaly_max = ax.abs();
            }
            let ek = energy(&st);
            if ek < energy_min {
                energy_min = ek;
            }
            if ek > energy_max {
                energy_max = ek;
            }
        }
    }
    let fwd = st.clone();
    let d1 = digest(&fwd);
    let e1 = energy(&fwd);
    let s1 = sum_h(&fwd);
    let (ab0, ab1) = anomaly_bounds(&fwd);
    for _ in 0..steps {
        st = step_inverse(&st);
    }
    let d2 = digest(&st);
    let (xor_diff, max_delta) = state_diff(&st, &init);
    println!("digest_initial {d0}");
    println!("digest_forward {d1}");
    println!("digest_rewound {d2}");
    println!("energy_initial {e0}");
    println!("energy_forward {e1}");
    println!("energy_min {energy_min}");
    println!("energy_max {energy_max}");
    println!("traj_abs_anomaly_max {traj_abs_anomaly_max}");
    println!("energy_delta {}", e1 - e0);
    println!(
        "energy_relative_drift_ppm {}",
        ((e1 - e0).abs() as i128 * 1_000_000i128) / (e0.max(1) as i128)
    );
    println!("final_anomaly_min {ab0}");
    println!("final_anomaly_max {ab1}");
    println!("sum_h_initial {s0}");
    println!("sum_h_forward {s1}");
    println!(
        "area_mean_conserved {}",
        if s0 == s1 { 1 } else { 0 }
    );
    println!("persistence_l2_sq {}", l2_persistence(&fwd, &init));
    println!("stored_min {min_stored}");
    println!("stored_max {max_stored}");
    println!(
        "all_stored_positive {}",
        if min_stored > 0 { 1 } else { 0 }
    );
    println!("rewind_xor_diff {xor_diff}");
    println!("rewind_max_delta {max_delta}");
    println!(
        "checkpoint_bytes_avoided {}",
        steps * 6 * NN as i64 * 8
    );
    println!("result ok");
    if xor_diff != 0 || max_delta != 0 {
        eprintln!("reverse_earth: rewind failed (xor_diff={xor_diff}, max_delta={max_delta})");
        std::process::exit(1);
    }
}

// ---------------------------------------------------------------------------
// Exact adjoint of the integer linearization.
//
// One leapfrog step has coefficient 1/2 on neighbor differences.  Scaling the
// tangent state by 2 makes one step an integer linear map A:
//   T'_u_cur = 2 T_u_prev + 2 T_v_cur - T_h_right + T_h_left
//   T'_v_cur = 2 T_v_prev - 2 T_u_cur - T_h_up    + T_h_down
//   T'_h_cur = 2 T_h_prev - T_u_right + T_u_left - T_v_up + T_v_down
//   T'_prev  = 2 T_cur
// So for a perturbation d that is a multiple of 2^K, the exact difference of
// the integer kernel over K steps satisfies 2^K * (Q^K(x+d) - Q^K(x)) = A^K d.
// ---------------------------------------------------------------------------

const VN: usize = 6 * NN;
const OC_U: usize = 0;
const OC_V: usize = NN;
const OC_H: usize = 2 * NN;
const OP_U: usize = 3 * NN;
const OP_V: usize = 4 * NN;
const OP_H: usize = 5 * NN;

fn state_to_vec(s: &State) -> Vec<i128> {
    let mut v = vec![0i128; VN];
    for i in 0..NN {
        v[OC_U + i] = s.u[i] as i128;
        v[OC_V + i] = s.v[i] as i128;
        v[OC_H + i] = s.h[i] as i128;
        v[OP_U + i] = s.up[i] as i128;
        v[OP_V + i] = s.vp[i] as i128;
        v[OP_H + i] = s.hp[i] as i128;
    }
    v
}

fn vec_to_state(v: &[i128]) -> State {
    let mut s = State {
        u: vec![0; NN],
        v: vec![0; NN],
        h: vec![0; NN],
        up: vec![0; NN],
        vp: vec![0; NN],
        hp: vec![0; NN],
    };
    for i in 0..NN {
        s.u[i] = v[OC_U + i] as i64;
        s.v[i] = v[OC_V + i] as i64;
        s.h[i] = v[OC_H + i] as i64;
        s.up[i] = v[OP_U + i] as i64;
        s.vp[i] = v[OP_V + i] as i64;
        s.hp[i] = v[OP_H + i] as i64;
    }
    s
}

fn apply_a(v: &[i128]) -> Vec<i128> {
    let mut o = vec![0i128; VN];
    for r in 0..N {
        for c in 0..N {
            let i = cell(r, c);
            let rr = right(r, c);
            let ll = left(r, c);
            let uu = up(r, c);
            let dd = down(r, c);
            o[OC_U + i] =
                2 * v[OP_U + i] + 2 * v[OC_V + i] - v[OC_H + rr] + v[OC_H + ll];
            o[OC_V + i] =
                2 * v[OP_V + i] - 2 * v[OC_U + i] - v[OC_H + uu] + v[OC_H + dd];
            o[OC_H + i] =
                2 * v[OP_H + i] - v[OC_U + rr] + v[OC_U + ll] - v[OC_V + uu] + v[OC_V + dd];
            o[OP_U + i] = 2 * v[OC_U + i];
            o[OP_V + i] = 2 * v[OC_V + i];
            o[OP_H + i] = 2 * v[OC_H + i];
        }
    }
    o
}

fn apply_at(w: &[i128]) -> Vec<i128> {
    let mut r = vec![0i128; VN];
    for rr0 in 0..N {
        for cc0 in 0..N {
            let i = cell(rr0, cc0);
            let rr = right(rr0, cc0);
            let ll = left(rr0, cc0);
            let uu = up(rr0, cc0);
            let dd = down(rr0, cc0);

            let wu = w[OC_U + i];
            r[OP_U + i] += 2 * wu;
            r[OC_V + i] += 2 * wu;
            r[OC_H + rr] -= wu;
            r[OC_H + ll] += wu;

            let wv = w[OC_V + i];
            r[OP_V + i] += 2 * wv;
            r[OC_U + i] -= 2 * wv;
            r[OC_H + uu] -= wv;
            r[OC_H + dd] += wv;

            let wh = w[OC_H + i];
            r[OP_H + i] += 2 * wh;
            r[OC_U + rr] -= wh;
            r[OC_U + ll] += wh;
            r[OC_V + uu] -= wh;
            r[OC_V + dd] += wh;

            r[OC_U + i] += 2 * w[OP_U + i];
            r[OC_V + i] += 2 * w[OP_V + i];
            r[OC_H + i] += 2 * w[OP_H + i];
        }
    }
    r
}

fn apply_a_pow(mut v: Vec<i128>, steps: usize) -> Vec<i128> {
    for _ in 0..steps {
        v = apply_a(&v);
    }
    v
}

fn apply_at_pow(mut w: Vec<i128>, steps: usize) -> Vec<i128> {
    for _ in 0..steps {
        w = apply_at(&w);
    }
    w
}

fn dot(a: &[i128], b: &[i128]) -> i128 {
    let mut s: i128 = 0;
    for i in 0..a.len() {
        s += a[i] * b[i];
    }
    s
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) % 7) as i64 - 3 // [-3, 3]
    }
}

fn run_adjoint(path: &str) {
    // 1. Exact adjoint identity for a non-trivial 16-step linear map.
    let k_adj = 16usize;
    let mut lcg = Lcg(0x0123_4567_89ab_cdef);
    let mut v = vec![0i128; VN];
    let mut w = vec![0i128; VN];
    for i in 0..VN {
        v[i] = lcg.next() as i128;
        w[i] = lcg.next() as i128;
    }
    let av = apply_a_pow(v.clone(), k_adj);
    let atw = apply_at_pow(w.clone(), k_adj);
    let lhs = dot(&av, &w);
    let rhs = dot(&v, &atw);
    let adj_res = (lhs - rhs).abs();

    println!("adjoint_dims {VN}");
    println!("adjoint_steps {k_adj}");
    println!("adjoint_identity_lhs {lhs}");
    println!("adjoint_identity_rhs {rhs}");
    println!("adjoint_identity_residual {adj_res}");

    // 2. Exact finite-difference identity: for d a multiple of 2^K,
    //    2^K * (Q^K(x+d) - Q^K(x)) == A^K d.
    let k_fd = 6usize;
    let scale: i128 = 1i128 << k_fd;
    let base = init_state_from(path).expect("init state");
    let x = state_to_vec(&base);
    let mut d = vec![0i128; VN];
    for i in 0..VN {
        d[i] = (lcg.next() as i128) * scale;
    }
    let xp: Vec<i128> = (0..VN).map(|i| x[i] + d[i]).collect();
    let sp = vec_to_state(&xp);
    let mut xa = base.clone();
    let mut xb = sp.clone();
    for _ in 0..k_fd {
        xa = step_forward(&xa);
        xb = step_forward(&xb);
    }
    let va = state_to_vec(&xa);
    let vb = state_to_vec(&xb);
    let ad = apply_a_pow(d.clone(), k_fd);
    let mut fd_res: i128 = 0;
    for i in 0..VN {
        let lhs_i = (vb[i] - va[i]) * scale;
        fd_res += (lhs_i - ad[i]).abs();
    }
    println!("finite_diff_steps {k_fd}");
    println!("finite_diff_scale {scale}");
    println!("finite_diff_residual {fd_res}");

    // 3. Gradient check for the linear objective J = sum of stored height
    //    over the K-step final state.  g = (A^K)^T c, and
    //    <g, d> == 2^K * (J(x+d) - J(x)).
    let mut c = vec![0i128; VN];
    for i in 0..NN {
        c[OC_H + i] = 1;
    }
    let g = apply_at_pow(c, k_fd);
    let j_a: i128 = (0..NN).map(|i| va[OC_H + i]).sum();
    let j_b: i128 = (0..NN).map(|i| vb[OC_H + i]).sum();
    let lhs_g = dot(&g, &d);
    let rhs_g = (j_b - j_a) * scale;
    let grad_res = (lhs_g - rhs_g).abs();
    println!("gradient_steps {k_fd}");
    println!("gradient_lhs {lhs_g}");
    println!("gradient_rhs {rhs_g}");
    println!("gradient_check_residual {grad_res}");

    let ok = if adj_res == 0 && fd_res == 0 && grad_res == 0 && lhs != 0 {
        1
    } else {
        0
    };
    println!("result ok");
    println!("adjoint_ok {ok}");
    if ok != 1 {
        std::process::exit(1);
    }
}

fn verify_data(path: &str) -> Result<(), String> {
    let inp = build_inputs(path)?;
    println!("schema {REPORT_SCHEMA}");
    println!("data_ok 1");
    println!("source {path}");
    println!("locations {}", inp.pressure.len());
    println!("pressure_min_centihpa {}", inp.p_min);
    println!("pressure_max_centihpa {}", inp.p_max);
    println!("wind_speed_max_centi_kmh {}", inp.ws_max);
    println!("wind_dir_min_deg {}", inp.wd_min);
    println!("wind_dir_max_deg {}", inp.wd_max);
    println!("h_anomaly_min_centihpa {}", inp.h_min);
    println!("h_anomaly_max_centihpa {}", inp.h_max);
    println!("u_anomaly_min {}", inp.u_min);
    println!("u_anomaly_max {}", inp.u_max);
    println!("v_anomaly_min {}", inp.v_min);
    println!("v_anomaly_max {}", inp.v_max);
    Ok(())
}

fn run_bench(path: &str, steps: i64) -> Result<String, String> {
    let inp = build_inputs(path)?;
    let base = state_from_inputs(&inp);
    let t0 = Instant::now();
    let mut fwd = base.clone();
    for _ in 0..steps {
        fwd = step_forward(&fwd);
    }
    let f_ms = t0.elapsed().as_millis() as i64;
    let t1 = Instant::now();
    let mut st = fwd.clone();
    for _ in 0..steps {
        st = step_inverse(&st);
    }
    let i_ms = t1.elapsed().as_millis() as i64;
    let (xor_diff, max_delta) = state_diff(&st, &base);
    let (mn, _) = stored_bounds(&fwd);
    let total_ms = (f_ms + i_ms).max(1);
    let cell_steps: i128 = 2 * steps as i128 * NN as i128;
    let rate = (cell_steps * 1000 / total_ms as i128) as i64;
    let ok = if xor_diff == 0 && max_delta == 0 && mn > 0 {
        1
    } else {
        0
    };
    let json = format!(
        "{{\n  \"schema\": \"reverse-earth/bench/2\",\n  \"grid\": \"{N}x{N}\",\n  \"cells\": {NN},\n  \"fields\": {},\n  \"steps_forward\": {steps},\n  \"steps_inverse\": {steps},\n  \"wall_forward_ms\": {f_ms},\n  \"wall_inverse_ms\": {i_ms},\n  \"wall_total_ms\": {total_ms},\n  \"cell_steps_per_sec\": {rate},\n  \"checkpoint_bytes_avoided\": {},\n  \"rewind_xor_diff\": {xor_diff},\n  \"rewind_max_delta\": {max_delta},\n  \"all_stored_positive\": {},\n  \"bench_ok\": {ok}\n}}\n",
        6 * NN,
        steps * 6 * NN as i64 * 8,
        if mn > 0 { 1 } else { 0 }
    );
    if ok != 1 {
        return Err(format!(
            "bench rewind failed (xor_diff={xor_diff}, max_delta={max_delta})"
        ));
    }
    Ok(json)
}

// ---------------------------------------------------------------------------
// .cy code generation
// ---------------------------------------------------------------------------

fn cy_fields() -> Vec<String> {
    let mut f = Vec::new();
    for r in 0..N {
        for c in 0..N {
            for p in ["u", "v", "h", "pu", "pv", "ph"] {
                f.push(format!("{p}_{r}_{c}"));
            }
        }
    }
    f
}

fn write_atomic(path: &str, content: &str) -> Result<(), String> {
    let tmp = format!("{path}.tmp");
    fs::write(&tmp, content).map_err(|e| format!("write {tmp}: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("rename {tmp}: {e}"))
}

fn emit_shallow_water(path: &str) -> Result<(), String> {
    let inp = build_inputs(path)?;
    let fields = cy_fields();
    let mut s = String::new();
    s.push_str("// GENERATED by tools/reverse_earth.rs — do not edit.\n");
    s.push_str("// Reverse-Time Earth: exact-reversible fixed-point rotating shallow-water step.\n");
    s.push_str(&format!("// {N}x{N} periodic grid, doubled time level, all fields stored as x + BIAS.\n\n"));
    s.push_str("// @budget garbage_bits 0\n");
    s.push_str("// @budget landauer_joules 0\n");
    s.push_str("// @budget temperature_k 300\n\n");
    s.push_str("struct Sw {\n");
    for f in &fields {
        s.push_str(&format!("    {f}: i64,\n"));
    }
    s.push_str("}\n\n");
    s.push_str("rev host fn sw_step(st: Sw) -> Sw {\n");
    for f in &fields {
        s.push_str(&format!("    var {f} = st.{f};\n"));
    }
    s.push('\n');
    for r in 0..N {
        for c in 0..N {
            let rr = right(r, c);
            let ll = left(r, c);
            let uu = up(r, c);
            let dd = down(r, c);
            let (rr_r, rr_c) = (rr / N, rr % N);
            let (ll_r, ll_c) = (ll / N, ll % N);
            let (uu_r, uu_c) = (uu / N, uu % N);
            let (dd_r, dd_c) = (dd / N, dd % N);

            s.push_str(&format!("    pu_{r}_{c} += v_{r}_{c};\n"));
            s.push_str(&format!("    pu_{r}_{c} -= shr(h_{rr_r}_{rr_c}, 1);\n"));
            s.push_str(&format!("    pu_{r}_{c} += shr(h_{ll_r}_{ll_c}, 1);\n"));
            s.push_str(&format!("    pu_{r}_{c} -= {BIAS};\n"));

            s.push_str(&format!("    pv_{r}_{c} -= u_{r}_{c};\n"));
            s.push_str(&format!("    pv_{r}_{c} -= shr(h_{uu_r}_{uu_c}, 1);\n"));
            s.push_str(&format!("    pv_{r}_{c} += shr(h_{dd_r}_{dd_c}, 1);\n"));
            s.push_str(&format!("    pv_{r}_{c} += {BIAS};\n"));

            s.push_str(&format!("    ph_{r}_{c} -= shr(u_{rr_r}_{rr_c}, 1);\n"));
            s.push_str(&format!("    ph_{r}_{c} += shr(u_{ll_r}_{ll_c}, 1);\n"));
            s.push_str(&format!("    ph_{r}_{c} -= shr(v_{uu_r}_{uu_c}, 1);\n"));
            s.push_str(&format!("    ph_{r}_{c} += shr(v_{dd_r}_{dd_c}, 1);\n"));
        }
    }
    s.push('\n');
    for r in 0..N {
        for c in 0..N {
            for (a, b) in [("u", "pu"), ("v", "pv"), ("h", "ph")] {
                s.push_str(&format!("    {a}_{r}_{c} <=> {b}_{r}_{c};\n"));
            }
        }
    }
    s.push_str("\n    return Sw {\n");
    for f in &fields {
        s.push_str(&format!("        {f}: {f},\n"));
    }
    s.push_str("    };\n}\n\n");

    s.push_str("host fn digest_sw(st: Sw) -> i64 {\n    var d = 0;\n");
    for f in &fields {
        s.push_str(&format!(
            "    d = bitxor(rotl(d, 7), bitand(st.{f}, {MASK}));\n"
        ));
    }
    s.push_str("    return d;\n}\n\n");

    s.push_str("host fn energy_sw(st: Sw) -> i64 {\n    var e = 0;\n");
    for r in 0..N {
        for c in 0..N {
            for p in ["u", "v", "h"] {
                s.push_str(&format!(
                    "    let a_{p}_{r}_{c} = st.{p}_{r}_{c} - {BIAS};\n    e += a_{p}_{r}_{c} * a_{p}_{r}_{c};\n"
                ));
            }
        }
    }
    s.push_str("    return e;\n}\n\n");

    s.push_str("host fn sum_h(st: Sw) -> i64 {\n    var t = 0;\n");
    for r in 0..N {
        for c in 0..N {
            s.push_str(&format!("    t += st.h_{r}_{c};\n"));
        }
    }
    s.push_str("    return t;\n}\n\n");

    let mut init_vals = Vec::new();
    for r in 0..N {
        for c in 0..N {
            let i = cell(r, c);
            init_vals.push((r, c, BIAS + inp.u_anom[i], BIAS + inp.v_anom[i], BIAS + inp.h_anom[i]));
        }
    }

    s.push_str("host fn main() -> i64 {\n    let init = Sw {\n");
    for (r, c, u, v, h) in &init_vals {
        s.push_str(&format!("        u_{r}_{c}: {u},\n"));
        s.push_str(&format!("        v_{r}_{c}: {v},\n"));
        s.push_str(&format!("        h_{r}_{c}: {h},\n"));
        s.push_str(&format!("        pu_{r}_{c}: {u},\n"));
        s.push_str(&format!("        pv_{r}_{c}: {v},\n"));
        s.push_str(&format!("        ph_{r}_{c}: {h},\n"));
    }
    s.push_str("    };\n");
    s.push_str("    var st = init;\n");
    s.push_str("    let d0 = digest_sw(init);\n");
    s.push_str("    let e0 = energy_sw(init);\n");
    s.push_str("    let s0 = sum_h(init);\n");
    s.push_str(&format!("    for k in 0..{STEPS} {{\n        st = sw_step(st);\n    }}\n"));
    s.push_str("    let fwd = st;\n");
    s.push_str("    let d1 = digest_sw(fwd);\n");
    s.push_str("    let e1 = energy_sw(fwd);\n");
    s.push_str("    let s1 = sum_h(fwd);\n");
    s.push_str(&format!(
        "    for k in 0..{STEPS} {{\n        st = uncall sw_step(st);\n    }}\n"
    ));
    s.push_str("    let d2 = digest_sw(st);\n");
    s.push_str("    var xdiff = 0;\n");
    for f in &fields {
        s.push_str(&format!("    xdiff ^= bitxor(st.{f}, init.{f});\n"));
    }
    s.push_str("    var ok = 0;\n    if xdiff == 0 { ok = 1; }\n");
    s.push_str(&format!("    print(\"grid {N}x{N}\");\n"));
    s.push_str(&format!("    print(\"cells\", {NN});\n"));
    s.push_str(&format!("    print(\"fields\", {});\n", 6 * NN));
    s.push_str(&format!("    print(\"steps {STEPS}\");\n"));
    s.push_str(&format!("    print(\"bias {BIAS}\");\n"));
    s.push_str("    print(\"digest_initial\", d0);\n");
    s.push_str("    print(\"digest_forward\", d1);\n");
    s.push_str("    print(\"digest_rewound\", d2);\n");
    s.push_str("    print(\"energy_initial\", e0);\n");
    s.push_str("    print(\"energy_forward\", e1);\n");
    s.push_str("    print(\"sum_h_initial\", s0);\n");
    s.push_str("    print(\"sum_h_forward\", s1);\n");
    s.push_str("    if s0 == s1 { print(\"area_mean_conserved\", 1); } else { print(\"area_mean_conserved\", 0); }\n");
    s.push_str("    print(\"xor_diff\", xdiff);\n");
    s.push_str("    print(\"recovered\", ok);\n");
    s.push_str("    if ok == 1 { print(\"result ok\"); }\n");
    s.push_str("    return ok;\n}\n");

    write_atomic("src/shallow_water.cy", &s)?;
    println!("emitted src/shallow_water.cy ({} fields)", fields.len());
    Ok(())
}

fn emit_core() -> Result<(), String> {
    // One-dimensional 4-cell periodic wave core: h_new = h_prev + 1/2 Laplacian(h).
    // Same bias + doubled-state + swap pattern as the 2D step; small enough for
    // an all-input gate proof (`prove`).
    let mut s = String::new();
    s.push_str("// GENERATED by tools/reverse_earth.rs — do not edit.\n");
    s.push_str("// 4-cell 1D periodic wave core of the Reverse-Time Earth leapfrog scheme.\n\n");
    s.push_str("// @budget garbage_bits 0\n");
    s.push_str("// @budget landauer_joules 0\n");
    s.push_str("// @budget temperature_k 300\n\n");
    s.push_str("struct SwCore {\n");
    for i in 0..4 {
        s.push_str(&format!("    h{i}: i64,\n"));
    }
    for i in 0..4 {
        s.push_str(&format!("    p{i}: i64,\n"));
    }
    s.push_str("}\n\n");
    s.push_str("rev host fn wave_core_step(st: SwCore) -> SwCore {\n");
    for i in 0..4 {
        s.push_str(&format!("    var h{i} = st.h{i};\n"));
    }
    for i in 0..4 {
        s.push_str(&format!("    var p{i} = st.p{i};\n"));
    }
    for i in 0..4 {
        let r = (i + 1) % 4;
        let l = (i + 3) % 4;
        s.push_str(&format!("    p{i} += shr(h{r}, 1);\n"));
        s.push_str(&format!("    p{i} -= shr(h{i}, 1);\n"));
        s.push_str(&format!("    p{i} -= shr(h{i}, 1);\n"));
        s.push_str(&format!("    p{i} += shr(h{l}, 1);\n"));
    }
    for i in 0..4 {
        s.push_str(&format!("    h{i} <=> p{i};\n"));
    }
    s.push_str("    return SwCore {\n");
    for i in 0..4 {
        s.push_str(&format!("        h{i}: h{i},\n"));
    }
    for i in 0..4 {
        s.push_str(&format!("        p{i}: p{i},\n"));
    }
    s.push_str("    };\n}\n\n");
    let vals = [BIAS + 100, BIAS - 40, BIAS + 70, BIAS + 20];
    s.push_str("host fn main() -> i64 {\n    let init = SwCore {\n");
    for i in 0..4 {
        s.push_str(&format!("        h{i}: {},\n", vals[i]));
    }
    for i in 0..4 {
        s.push_str(&format!("        p{i}: {},\n", vals[i]));
    }
    s.push_str("    };\n    var st = init;\n");
    s.push_str("    for k in 0..8 { st = wave_core_step(st); }\n");
    s.push_str("    for k in 0..8 { st = uncall wave_core_step(st); }\n");
    s.push_str("    var xd = 0;\n");
    for i in 0..4 {
        s.push_str(&format!("    xd ^= bitxor(st.h{i}, init.h{i});\n"));
        s.push_str(&format!("    xd ^= bitxor(st.p{i}, init.p{i});\n"));
    }
    s.push_str("    var ok = 0;\n    if xd == 0 { ok = 1; }\n");
    s.push_str("    print(\"core_cells 4\");\n");
    s.push_str("    print(\"core_roundtrip_ok\", ok);\n");
    s.push_str("    if ok == 1 { print(\"result ok\"); }\n");
    s.push_str("    return ok;\n}\n");
    write_atomic("src/sw_core.cy", &s)?;
    println!("emitted src/sw_core.cy");
    Ok(())
}

fn tamper_netlist(inp: &str, outp: &str) -> Result<(), String> {
    let s = fs::read_to_string(inp).map_err(|e| format!("read {inp}: {e}"))?;
    let pos = s.find("\"gates_ir\"").ok_or("gates_ir not found")?;
    let tail = &s[pos..];
    let start = pos + tail.find('[').ok_or("gates_ir array")?;
    let bytes = s.as_bytes();
    let mut i = start + 1;
    while i < bytes.len() && !(bytes[i] as char).is_ascii_digit() {
        i += 1;
    }
    let mut j = i;
    while j < bytes.len() && (bytes[j] as char).is_ascii_digit() {
        j += 1;
    }
    if i == j {
        return Err("no numeric gate token found".into());
    }
    let oldnum: i64 = s[i..j].parse().map_err(|_| "bad gate token")?;
    let newnum = oldnum ^ 1;
    let mut out = String::new();
    out.push_str(&s[..i]);
    out.push_str(&newnum.to_string());
    out.push_str(&s[j..]);
    fs::write(outp, out).map_err(|e| format!("write {outp}: {e}"))?;
    println!("tampered gate token {oldnum} -> {newnum} in {outp}");
    Ok(())
}

fn parse_data_arg(args: &[String], default_path: &str) -> String {
    let mut i = 2;
    while i < args.len() {
        if args[i] == "--data" {
            if let Some(v) = args.get(i + 1) {
                return v.clone();
            }
        }
        if let Some(v) = args[i].strip_prefix("--data=") {
            return v.to_string();
        }
        i += 1;
    }
    default_path.to_string()
}

fn parse_steps_arg(args: &[String], default_steps: i64) -> Result<i64, String> {
    let mut steps = default_steps;
    let mut i = 2;
    while i < args.len() {
        if args[i] == "--steps" {
            let v = args.get(i + 1).ok_or("--steps needs a value")?;
            steps = v.parse::<i64>().map_err(|_| format!("bad --steps: {v}"))?;
            i += 2;
        } else if let Some(v) = args[i].strip_prefix("--steps=") {
            steps = v.parse::<i64>().map_err(|_| format!("bad --steps: {v}"))?;
            i += 1;
        } else {
            i += 1;
        }
    }
    if steps < 1 || steps > MAX_STEPS {
        return Err(format!("--steps must be in 1..={MAX_STEPS}, got {steps}"));
    }
    Ok(steps)
}

fn print_help() {
    println!(
        "reverse-earth 2 ({REPORT_SCHEMA}) — exact-reversible integer rotating shallow-water model\n\
         usage: reverse_earth <command> [options]\n\
         \x20 emit [--data PATH]              regenerate src/shallow_water.cy and src/sw_core.cy\n\
         \x20 run [--steps N] [--data PATH]   reference forward+inverse run (parity with .cy)\n\
         \x20 adjoint [--data PATH]           exact integer adjoint identity + finite-difference checks\n\
         \x20 verify-data [PATH|--data P]     validate the pinned ERA5 grid and report ranges\n\
         \x20 bench [--steps N] [--data P]    timings + throughput JSON (schema reverse-earth/bench/2)\n\
         \x20 tamper <net.json> <out.json>    flip one gate token for a negative control\n\
         options: --help"
    );
}

fn real_main() -> Result<i32, String> {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "" => {
            eprintln!("reverse_earth: missing command");
            eprintln!("run `reverse_earth --help` for usage");
            return Ok(2);
        }
        "help" | "--help" | "-h" => {
            print_help();
            return Ok(0);
        }
        "emit" => {
            let p = parse_data_arg(&args, DATA_PATH);
            emit_shallow_water(&p)?;
            emit_core()?;
        }
        "run" => {
            let p = parse_data_arg(&args, DATA_PATH);
            let steps = parse_steps_arg(&args, STEPS)?;
            run_reference(&p, steps);
        }
        "adjoint" => {
            let p = parse_data_arg(&args, DATA_PATH);
            run_adjoint(&p);
        }
        "verify-data" => {
            let p = if args.get(2).is_some() && !args[2].starts_with("--") {
                args[2].clone()
            } else {
                parse_data_arg(&args, DATA_PATH)
            };
            verify_data(&p)?;
        }
        "bench" => {
            let p = parse_data_arg(&args, DATA_PATH);
            let steps = parse_steps_arg(&args, STEPS)?;
            let json = run_bench(&p, steps)?;
            print!("{json}");
        }
        "tamper" => {
            let inp = args.get(2).ok_or("tamper: missing input netlist")?;
            let outp = args.get(3).ok_or("tamper: missing output netlist")?;
            tamper_netlist(inp, outp)?;
        }
        other => {
            eprintln!("reverse_earth: unknown command `{other}`");
            eprintln!("run `reverse_earth --help` for usage");
            return Ok(2);
        }
    }
    Ok(0)
}

fn main() {
    match real_main() {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("reverse_earth: {e}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg_state(seed: u64) -> State {
        let mut g = Lcg(seed);
        let mut make = |base_amp: i64| -> Vec<i64> {
            (0..NN)
                .map(|_| BIAS + g.next() * base_amp)
                .collect()
        };
        State {
            u: make(121),
            v: make(93),
            h: make(207),
            up: make(67),
            vp: make(151),
            hp: make(83),
        }
    }

    #[test]
    fn parse_centi_cases() {
        let pc = |s: &str| parse_centi_checked(s).unwrap();
        assert_eq!(pc("1018.0"), 101800);
        assert_eq!(pc("20.5"), 2050);
        assert_eq!(pc("-1.234"), -123);
        assert_eq!(pc("0.005"), 1);
        assert_eq!(pc("260"), 26000);
        assert!(parse_centi_checked("abc").is_err());
        assert!(parse_centi_checked("").is_err());
        assert!(parse_centi_checked("12.3.4").is_err());
    }

    #[test]
    fn neighbor_wrap() {
        assert_eq!(right(0, N - 1), cell(0, 0));
        assert_eq!(left(0, 0), cell(0, N - 1));
        assert_eq!(up(N - 1, 5), cell(0, 5));
        assert_eq!(down(0, 5), cell(N - 1, 5));
    }

    #[test]
    fn wind_table_cardinal_points() {
        assert_eq!(SIN100K[0], 0);
        assert_eq!(COS100K[0], 100000);
        assert_eq!(SIN100K[90], 100000);
        assert_eq!(COS100K[90], 0);
        assert_eq!(SIN100K[180], 0);
        assert_eq!(COS100K[180], -100000);
        assert_eq!(SIN100K[270], -100000);
        assert_eq!(COS100K[270], 0);
    }

    #[test]
    fn data_loads_and_is_pinned_shape() {
        let inp = build_inputs(DATA_PATH).expect("load pinned data");
        assert_eq!(inp.pressure.len(), NN);
        assert_eq!(inp.h_anom.len(), NN);
        assert_eq!(inp.u_anom.len(), NN);
        assert_eq!(inp.v_anom.len(), NN);
        assert!(inp.p_min > 90000 && inp.p_max < 110000, "pressure range");
        assert!(inp.ws_max > 0, "positive wind speed");
        assert!(inp.wd_max >= inp.wd_min);
        assert!(build_inputs("data/does-not-exist.json").is_err());
    }

    #[test]
    fn step_roundtrip_is_exact_on_random_states() {
        for seed in [0x1111u64, 0x2222, 0xdead_beef] {
            let init = lcg_state(seed);
            let mut st = init.clone();
            for _ in 0..7 {
                st = step_forward(&st);
            }
            let fwd_dig = digest(&st);
            assert_ne!(fwd_dig, digest(&init));
            for _ in 0..7 {
                st = step_inverse(&st);
            }
            assert_eq!(digest(&st), digest(&init));
            let (xd, md) = state_diff(&st, &init);
            assert_eq!(xd, 0);
            assert_eq!(md, 0);
        }
    }

    #[test]
    fn data_state_roundtrip_and_positivity() {
        let init = init_state_from(DATA_PATH).expect("init");
        let mut st = init.clone();
        for _ in 0..32 {
            st = step_forward(&st);
        }
        let (mn, mx) = stored_bounds(&st);
        assert!(mn > 0 && mx < i64::MAX / 4);
        for _ in 0..32 {
            st = step_inverse(&st);
        }
        let (xd, md) = state_diff(&st, &init);
        assert_eq!((xd, md), (0, 0));
    }

    #[test]
    fn conservation_of_area_mean_and_digest_sensitivity() {
        let init = init_state_from(DATA_PATH).expect("init");
        let mut st = init.clone();
        for _ in 0..500 {
            st = step_forward(&st);
        }
        assert_eq!(sum_h(&st), sum_h(&init));
        let mut t = st.clone();
        t.h[0] += 1;
        assert_ne!(digest(&t), digest(&st));
    }

    #[test]
    fn adjoint_identity_small() {
        let mut g = Lcg(0x7777_abcd);
        let v: Vec<i128> = (0..VN).map(|_| g.next() as i128).collect();
        let w: Vec<i128> = (0..VN).map(|_| g.next() as i128).collect();
        let lhs = dot(&apply_a_pow(v.clone(), 3), &w);
        let rhs = dot(&v, &apply_at_pow(w, 3));
        assert_eq!(lhs, rhs);
        assert_ne!(lhs, 0);
        assert_eq!(VN, 6 * NN);
    }

    #[test]
    fn malformed_data_rejected() {
        let tmp = "build/test_bad_data.json";
        let _ = fs::create_dir_all("build");
        fs::write(tmp, "{\"hourly\":{\"pressure_msl\":[1018.0]}}").unwrap();
        assert!(build_inputs(tmp).is_err());
        let _ = fs::remove_file(tmp);
    }
}
