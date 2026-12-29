// hv_shell — production host reference monitor, receipt writer, live RPC driver,
// benchmark, verifier, and deterministic model fuzzer for the Reversible
// Hypervisor. Pure Rust, std only. Any mismatch exits non-zero (fail closed).

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

const TENANTS: usize = 4;
const REGS: usize = 4;
const MEMS: usize = 8;
const TICKS: usize = 512;
const GUARD_VALUE: i64 = 1515870810;
const STATE_FIELDS: usize = 52;
const STATE_BITS: usize = STATE_FIELDS * 64;
const CONTEXT_WORDS: usize = 5;
const TAPE_BYTES: usize = TICKS * CONTEXT_WORDS * 8;
const SNAPSHOT_BYTES: usize = TICKS * STATE_FIELDS * 8;
const RECEIPTS_SPEC: &str = "revhypervisor-receipts/0.2";
const RPC_ROLES: [&str; 4] = ["GuestA", "GuestB", "GuestC", "GuestD"];

const FIELDS: [&str; STATE_FIELDS] = [
    "a0", "a1", "a2", "a3", "am0", "am1", "am2", "am3", "am4", "am5", "am6", "am7", "ga",
    "b0", "b1", "b2", "b3", "bm0", "bm1", "bm2", "bm3", "bm4", "bm5", "bm6", "bm7", "gb",
    "c0", "c1", "c2", "c3", "cm0", "cm1", "cm2", "cm3", "cm4", "cm5", "cm6", "cm7", "gc",
    "d0", "d1", "d2", "d3", "dm0", "dm1", "dm2", "dm3", "dm4", "dm5", "dm6", "dm7", "gd",
];

const INIT: [i64; STATE_FIELDS] = [
    1, 0, 0, 0, 3, -5, 11, 7, 13, -2, 9, 4, GUARD_VALUE,
    2, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, GUARD_VALUE,
    5, 0, 0, 0, 17, -9, 4, 6, 21, 0, -7, 12, GUARD_VALUE,
    7, 0, 0, 0, -1, 8, 15, -4, 6, 9, 2, -3, GUARD_VALUE,
];

fn reg_idx(t: usize, r: usize) -> usize {
    t * 13 + r
}
fn mem_idx(t: usize, m: usize) -> usize {
    t * 13 + 4 + m
}
fn guard_idx(t: usize) -> usize {
    t * 13 + 12
}
fn fidx(name: &str) -> Option<usize> {
    FIELDS.iter().position(|f| *f == name)
}
fn guards_intact(st: &[i64]) -> bool {
    (0..TENANTS).all(|t| st[guard_idx(t)] == GUARD_VALUE)
}
fn guards_vec(st: &[i64]) -> Vec<i64> {
    (0..TENANTS).map(|t| st[guard_idx(t)]).collect()
}
fn bstr(b: bool) -> &'static str {
    if b { "true" } else { "false" }
}

fn sha256_hex(data: &[u8]) -> String {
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
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(temp1);
            d = c; c = b; b = a; a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e); h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g); h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::new();
    for x in h { out.push_str(&format!("{x:08x}")); }
    out
}

fn canonical(vals: &[i64]) -> String {
    FIELDS.iter().enumerate().map(|(i, f)| format!("{f}={}", vals[i])).collect::<Vec<_>>().join(",")
}
fn state_hash(vals: &[i64]) -> String {
    sha256_hex(canonical(vals).as_bytes())
}

fn die(msg: &str) -> ! {
    eprintln!("hv_shell FAIL: {msg}");
    std::process::exit(1);
}
fn usage() -> ! {
    eprintln!("usage: hv_shell <run|status|verify|bench|rpc|fuzz> [options]");
    eprintln!("  run    --coyote <bin> --root <repo> --out <artifacts>   all scenarios + receipts + timings");
    eprintln!("  status --out <artifacts>                                print receipt summary");
    eprintln!("  verify --out <artifacts>                                recompute oracles and verify receipts");
    eprintln!("  bench  --out <artifacts> [--iters N]                    oracle throughput benchmark");
    eprintln!("  rpc    --root <repo> --out <artifacts>                  live loopback four-guest RPC trace");
    eprintln!("  fuzz   --out <artifacts> [--cases N] [--seed N]          deterministic model fuzzer");
    std::process::exit(2);
}

#[derive(Clone)]
struct Opts {
    coyote: PathBuf,
    root: PathBuf,
    out: PathBuf,
    iters: u64,
    cases: u64,
    seed: u64,
}
fn default_coyote() -> PathBuf {
    if let Ok(c) = std::env::var("COYOTE") {
        if !c.is_empty() { return PathBuf::from(c); }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/Users/adamclark".into());
    PathBuf::from(format!("{home}/coyote-apple/target/release/coyote-apple"))
}
fn parse_opts(args: &[String]) -> Opts {
    let mut o = Opts {
        coyote: default_coyote(),
        root: PathBuf::from("."),
        out: PathBuf::from("artifacts"),
        iters: 200,
        cases: 24,
        seed: 0x5eed_1234,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--coyote" | "--root" | "--out" | "--iters" | "--cases" | "--seed" => {
                let key = args[i].clone();
                i += 1;
                if i >= args.len() {
                    eprintln!("hv_shell: missing value for {key}");
                    std::process::exit(2);
                }
                let v = args[i].clone();
                match key.as_str() {
                    "--coyote" => o.coyote = PathBuf::from(v),
                    "--root" => o.root = PathBuf::from(v),
                    "--out" => o.out = PathBuf::from(v),
                    "--iters" => o.iters = v.parse().unwrap_or_else(|_| { eprintln!("bad --iters {v}"); std::process::exit(2); }),
                    "--cases" => o.cases = v.parse().unwrap_or_else(|_| { eprintln!("bad --cases {v}"); std::process::exit(2); }),
                    "--seed" => o.seed = v.parse().unwrap_or_else(|_| { eprintln!("bad --seed {v}"); std::process::exit(2); }),
                    _ => unreachable!(),
                }
            }
            "--help" | "-h" => usage(),
            other => { eprintln!("hv_shell: unknown option {other}"); usage(); }
        }
        i += 1;
    }
    if o.iters == 0 { eprintln!("hv_shell: --iters must be > 0"); std::process::exit(2); }
    if o.cases == 0 { eprintln!("hv_shell: --cases must be > 0"); std::process::exit(2); }
    o
}

#[derive(Clone, Debug)]
struct ScenarioMeta {
    name: String,
    bad_tick: usize,
    fault_ticks: Vec<usize>,
    fault_kernels: Vec<String>,
    description: String,
}

fn read_index(path: &Path) -> Result<Vec<ScenarioMeta>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut lines = text.lines();
    let header = lines.next().ok_or_else(|| format!("{}: empty index", path.display()))?;
    if header != "scenario\tbad_tick\tfault_ticks\tfault_kernels\tdescription" {
        return Err(format!("{}: bad index header", path.display()));
    }
    let mut out = Vec::new();
    for (ln, line) in lines.enumerate() {
        if line.trim().is_empty() { continue; }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() != 5 { return Err(format!("index line {}: expected 5 columns", ln + 2)); }
        let bad_tick: usize = c[1].parse().map_err(|_| format!("index line {}: bad bad_tick", ln + 2))?;
        let fault_ticks: Vec<usize> = if c[2].is_empty() { Vec::new() } else {
            c[2].split(',').map(|x| x.parse::<usize>().map_err(|_| format!("index line {}: bad fault tick {x}", ln + 2))).collect::<Result<Vec<_>, _>>()?
        };
        let fault_kernels: Vec<String> = if c[3].is_empty() { Vec::new() } else {
            c[3].split(',').map(|x| x.to_string()).collect()
        };
        if fault_ticks.is_empty() { return Err(format!("scenario {} has no fault ticks", c[0])); }
        if fault_ticks.iter().min() != Some(&bad_tick) {
            return Err(format!("scenario {} bad_tick {} != min fault tick", c[0], bad_tick));
        }
        out.push(ScenarioMeta {
            name: c[0].to_string(),
            bad_tick,
            fault_ticks,
            fault_kernels,
            description: c[4].to_string(),
        });
    }
    if out.is_empty() { return Err(format!("{}: no scenarios", path.display())); }
    Ok(out)
}

#[derive(Clone, Debug)]
struct Row {
    tick: usize,
    guest: usize,
    opcode: String,
    dst: usize,
    src: usize,
    imm: i64,
    role: String,
    fault_kernel: Option<String>,
}

fn is_valid_opcode(op: &str) -> bool {
    matches!(
        op,
        "xor_reg" | "add_reg" | "sub_reg" | "xor_imm" | "add_imm" | "sub_imm"
            | "xor_mem_reg" | "add_mem_reg" | "sub_mem_reg"
            | "xor_reg_mem" | "add_reg_mem" | "xor_imm_mem" | "add_imm_mem"
            | "fault_xor" | "fault_add_xor"
    )
}

fn read_tape(path: &Path) -> Result<Vec<Row>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut lines = text.lines();
    let header = lines.next().ok_or_else(|| format!("{}: empty tape", path.display()))?;
    if header != "tick\tguest\topcode\tdst\tsrc\timm\trole\tfault_kernel" {
        return Err(format!("{}: bad tape header", path.display()));
    }
    let mut rows = Vec::new();
    for (ln, line) in lines.enumerate() {
        if line.trim().is_empty() { continue; }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() != 8 { return Err(format!("{}: tape line {} has {} columns", path.display(), ln + 2, c.len())); }
        let tick: usize = c[0].parse().map_err(|_| format!("tape line {}: bad tick", ln + 2))?;
        if tick != rows.len() { return Err(format!("tape line {}: tick {} out of order", ln + 2, tick)); }
        let guest = match c[1] {
            "A" => 0, "B" => 1, "C" => 2, "D" => 3,
            other => return Err(format!("tape line {}: bad guest {other}", ln + 2)),
        };
        if !is_valid_opcode(c[2]) { return Err(format!("tape line {}: bad opcode {}", ln + 2, c[2])); }
        let dst = fidx(c[3]).ok_or_else(|| format!("tape line {}: bad dst {}", ln + 2, c[3]))?;
        let src = fidx(c[4]).ok_or_else(|| format!("tape line {}: bad src {}", ln + 2, c[4]))?;
        let imm: i64 = c[5].parse().map_err(|_| format!("tape line {}: bad imm", ln + 2))?;
        let fault_kernel = if c[7] == "-" { None } else { Some(c[7].to_string()) };
        let is_fault = c[2].starts_with("fault_");
        if is_fault != fault_kernel.is_some() {
            return Err(format!("tape line {}: fault opcode/kernel mismatch", ln + 2));
        }
        rows.push(Row {
            tick, guest, opcode: c[2].to_string(), dst, src, imm,
            role: c[6].to_string(), fault_kernel,
        });
    }
    Ok(rows)
}

fn apply_forward(st: &mut [i64], r: &Row) {
    let d = r.dst;
    let s = r.src;
    match r.opcode.as_str() {
        "xor_reg" | "xor_mem_reg" | "xor_reg_mem" => st[d] ^= st[s],
        "add_reg" | "add_mem_reg" | "add_reg_mem" => st[d] = st[d].wrapping_add(st[s]),
        "sub_reg" | "sub_mem_reg" => st[d] = st[d].wrapping_sub(st[s]),
        "xor_imm" | "xor_imm_mem" => st[d] ^= r.imm,
        "add_imm" | "add_imm_mem" => st[d] = st[d].wrapping_add(r.imm),
        "sub_imm" => st[d] = st[d].wrapping_sub(r.imm),
        "fault_xor" => { st[d] ^= r.imm; st[s] ^= r.imm; }
        "fault_add_xor" => { st[d] = st[d].wrapping_add(r.imm); st[s] ^= r.imm; }
        other => panic!("unknown opcode {other}"),
    }
}
fn apply_inverse(st: &mut [i64], r: &Row) {
    let d = r.dst;
    let s = r.src;
    match r.opcode.as_str() {
        "xor_reg" | "xor_mem_reg" | "xor_reg_mem" => st[d] ^= st[s],
        "add_reg" | "add_mem_reg" | "add_reg_mem" => st[d] = st[d].wrapping_sub(st[s]),
        "sub_reg" | "sub_mem_reg" => st[d] = st[d].wrapping_add(st[s]),
        "xor_imm" | "xor_imm_mem" => st[d] ^= r.imm,
        "add_imm" | "add_imm_mem" => st[d] = st[d].wrapping_sub(r.imm),
        "sub_imm" => st[d] = st[d].wrapping_add(r.imm),
        "fault_xor" => { st[d] ^= r.imm; st[s] ^= r.imm; }
        "fault_add_xor" => { st[s] ^= r.imm; st[d] = st[d].wrapping_sub(r.imm); }
        other => panic!("unknown opcode {other}"),
    }
}

struct SimResult {
    initial: Vec<i64>,
    pre_state: Vec<i64>,
    after_all: Vec<i64>,
    rewind_all: Vec<i64>,
    rewind_pre: Vec<i64>,
    first_violation: Option<usize>,
    guards_before_fault_ok: bool,
    post_guards_corrupted: bool,
    reverse_ok: bool,
    rewind_pre_ok: bool,
}

fn simulate(rows: &[Row], bad_tick: usize) -> SimResult {
    let mut st = INIT.to_vec();
    let mut pre_state = INIT.to_vec();
    let mut first_violation: Option<usize> = None;
    let mut guards_before_fault_ok = true;
    for (i, row) in rows.iter().enumerate() {
        if i == bad_tick { pre_state = st.clone(); }
        if i < bad_tick && !guards_intact(&st) { guards_before_fault_ok = false; }
        apply_forward(&mut st, row);
        if first_violation.is_none() && !guards_intact(&st) { first_violation = Some(row.tick); }
    }
    if !guards_intact(&pre_state) { guards_before_fault_ok = false; }
    let after_all = st.clone();
    let post_guards_corrupted = !guards_intact(&after_all);
    for row in rows.iter().rev() { apply_inverse(&mut st, row); }
    let reverse_ok = st == INIT.to_vec();
    let rewind_all = st;
    let mut rw = after_all.clone();
    for i in (bad_tick..rows.len()).rev() { apply_inverse(&mut rw, &rows[i]); }
    let rewind_pre = rw;
    let rewind_pre_ok = rewind_pre == pre_state;
    SimResult {
        initial: INIT.to_vec(),
        pre_state, after_all, rewind_all, rewind_pre,
        first_violation, guards_before_fault_ok, post_guards_corrupted,
        reverse_ok, rewind_pre_ok,
    }
}

struct CyRun { stdout: String, ms: f64 }
fn run_cy(coyote: &Path, root: &Path, rel: &str) -> CyRun {
    let t0 = Instant::now();
    let out = Command::new(coyote).arg("run").arg(root.join(rel)).arg("--cpu").current_dir(root).output()
        .unwrap_or_else(|e| die(&format!("failed to run coyote on {rel}: {e}")));
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    if !out.status.success() {
        die(&format!(
            "coyote run {rel} failed (exit {:?})\nstdout:\n{}\nstderr:\n{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    CyRun { stdout: String::from_utf8_lossy(&out.stdout).into_owned(), ms }
}
fn parse_states(stdout: &str) -> Vec<Vec<i64>> {
    let mut out = Vec::new();
    for line in stdout.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("S ") {
            let nums: Vec<i64> = rest.split_whitespace().map(|x| x.parse::<i64>().unwrap_or_else(|_| panic!("bad state number: {x}"))).collect();
            assert_eq!(nums.len(), STATE_FIELDS, "state line has {} fields, expected {STATE_FIELDS}", nums.len());
            out.push(nums);
        }
    }
    out
}
fn one_line_value(stdout: &str, prefix: &str) -> Option<String> {
    for l in stdout.lines() {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix(prefix) { return Some(rest.trim().to_string()); }
    }
    None
}
fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() { fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?; }
    let tmp = PathBuf::from(format!("{}.tmp", path.display()));
    fs::write(&tmp, content).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("rename {}: {e}", tmp.display()))?;
    Ok(())
}

struct ScenarioResult {
    meta: ScenarioMeta,
    first_violation: usize,
    pre_state: String,
    post_guards: Vec<i64>,
    rewind_guards: Vec<i64>,
    hashes: BTreeMap<&'static str, String>,
    checks: BTreeMap<&'static str, bool>,
    all_ok: bool,
    run_ms: f64,
    prefix_ms: f64,
    rewind_ms: f64,
}

fn fmt_i64_vec(v: &[i64]) -> String {
    format!("[{}]", v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "))
}

fn receipts_json(results: &[ScenarioResult], total_checks: usize, passed_checks: usize) -> String {
    let mut s = String::from("{\n");
    s.push_str(&format!("  \"spec\": \"{RECEIPTS_SPEC}\",\n"));
    s.push_str(&format!("  \"tenants\": {TENANTS},\n"));
    s.push_str(&format!("  \"ticks\": {TICKS},\n"));
    s.push_str(&format!("  \"state_fields\": {STATE_FIELDS},\n"));
    s.push_str(&format!("  \"state_bytes\": {},\n", STATE_FIELDS * 8));
    s.push_str(&format!("  \"state_bits\": {STATE_BITS},\n"));
    s.push_str(&format!("  \"context_words_per_tick\": {CONTEXT_WORDS},\n"));
    s.push_str(&format!("  \"tape_bytes\": {TAPE_BYTES},\n"));
    s.push_str(&format!("  \"snapshot_bytes_for_all_ticks\": {SNAPSHOT_BYTES},\n"));
    s.push_str("  \"scenarios\": [\n");
    for (i, r) in results.iter().enumerate() {
        s.push_str("    {\n");
        s.push_str(&format!("      \"name\": \"{}\",\n", r.meta.name));
        s.push_str(&format!("      \"description\": \"{}\",\n", r.meta.description.replace('"', "'")));
        s.push_str(&format!("      \"bad_tick\": {},\n", r.meta.bad_tick));
        s.push_str(&format!("      \"fault_ticks\": [{}],\n", r.meta.fault_ticks.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ")));
        s.push_str(&format!("      \"fault_kernels\": [{}],\n", r.meta.fault_kernels.iter().map(|k| format!("\"{k}\"")).collect::<Vec<_>>().join(", ")));
        s.push_str(&format!("      \"first_violation_tick\": {},\n", r.first_violation));
        s.push_str(&format!("      \"rewind_uncall_ticks\": {},\n", TICKS - r.meta.bad_tick));
        s.push_str(&format!("      \"pre_fault_state\": \"{}\",\n", r.pre_state));
        s.push_str(&format!("      \"post_guards\": {},\n", fmt_i64_vec(&r.post_guards)));
        s.push_str(&format!("      \"rewind_guards\": {},\n", fmt_i64_vec(&r.rewind_guards)));
        s.push_str("      \"hashes\": {\n");
        let hk: Vec<&&'static str> = r.hashes.keys().collect();
        for (n, k) in hk.iter().enumerate() {
            s.push_str(&format!("        \"{}\": \"{}\"{}\n", k, r.hashes[*k], if n + 1 < hk.len() { "," } else { "" }));
        }
        s.push_str("      },\n");
        s.push_str("      \"checks\": {\n");
        let ck: Vec<&&'static str> = r.checks.keys().collect();
        for (n, k) in ck.iter().enumerate() {
            s.push_str(&format!("        \"{}\": {}{}\n", k, bstr(r.checks[*k]), if n + 1 < ck.len() { "," } else { "" }));
        }
        s.push_str("      },\n");
        s.push_str(&format!("      \"all_ok\": {}\n", bstr(r.all_ok)));
        s.push_str("    }");
        if i + 1 < results.len() { s.push(','); }
        s.push('\n');
    }
    s.push_str("  ],\n");
    s.push_str(&format!("  \"scenarios_total\": {},\n", results.len()));
    s.push_str(&format!("  \"scenarios_passed\": {},\n", results.iter().filter(|r| r.all_ok).count()));
    s.push_str(&format!("  \"checks_total\": {total_checks},\n"));
    s.push_str(&format!("  \"checks_passed\": {passed_checks},\n"));
    s.push_str(&format!("  \"all_ok\": {}\n", bstr(results.iter().all(|r| r.all_ok) && passed_checks == total_checks)));
    s.push_str("}\n");
    s
}

fn cmd_run(args: &[String]) -> Result<(), String> {
    let o = parse_opts(args);
    if !o.coyote.is_file() {
        return Err(format!("coyote binary not found: {}", o.coyote.display()));
    }
    let index_path = o.out.join("scenarios/index.tsv");
    let metas = read_index(&index_path)?;
    let mut results: Vec<ScenarioResult> = Vec::new();
    let mut total_checks = 0usize;
    let mut passed_checks = 0usize;
    let mut total_ms = 0.0f64;
    let mut total_tick_calls: u64 = 0;

    for meta in &metas {
        let tape_path = o.out.join("scenarios").join(&meta.name).join("tape.tsv");
        let rows = read_tape(&tape_path)?;
        if rows.len() != TICKS {
            return Err(format!("{}: tape has {} rows, expected {TICKS}", meta.name, rows.len()));
        }
        let fault_rows: Vec<usize> = rows.iter().filter(|r| r.fault_kernel.is_some()).map(|r| r.tick).collect();
        if fault_rows != meta.fault_ticks {
            return Err(format!("{}: tape fault ticks {:?} != index {:?}", meta.name, fault_rows, meta.fault_ticks));
        }
        let sim = simulate(&rows, meta.bad_tick);

        let run_rel = format!("src/scenario_{}_run.cy", meta.name);
        let pre_rel = format!("src/scenario_{}_prefix.cy", meta.name);
        let rew_rel = format!("src/scenario_{}_rewind.cy", meta.name);
        let r_run = run_cy(&o.coyote, &o.root, &run_rel);
        let r_pre = run_cy(&o.coyote, &o.root, &pre_rel);
        let r_rew = run_cy(&o.coyote, &o.root, &rew_rel);

        let s_run = parse_states(&r_run.stdout);
        let s_pre = parse_states(&r_pre.stdout);
        let s_rew = parse_states(&r_rew.stdout);
        if s_run.len() != 3 { return Err(format!("{}: run printed {} state lines, expected 3", meta.name, s_run.len())); }
        if s_pre.len() != 1 { return Err(format!("{}: prefix printed {} state lines, expected 1", meta.name, s_pre.len())); }
        if s_rew.len() != 2 { return Err(format!("{}: rewind printed {} state lines, expected 2", meta.name, s_rew.len())); }

        let roundtrip_flag = one_line_value(&r_run.stdout, "roundtrip ok =").map(|v| v == "1").unwrap_or(false);
        let rewind_ticks_txt = one_line_value(&r_rew.stdout, "rewind ticks =").unwrap_or_default();
        let first_violation = sim.first_violation.unwrap_or(usize::MAX);

        let h_init = state_hash(&s_run[0]);
        let h_all = state_hash(&s_run[1]);
        let h_roundtrip = state_hash(&s_run[2]);
        let h_pre = state_hash(&s_pre[0]);
        let h_rew_all = state_hash(&s_rew[0]);
        let h_rew_pre = state_hash(&s_rew[1]);
        let oracle_h_pre = state_hash(&sim.pre_state);
        let oracle_h_all = state_hash(&sim.after_all);
        let oracle_h_init = state_hash(&sim.initial);
        let oracle_h_rew_pre = state_hash(&sim.rewind_pre);

        let post_guards = guards_vec(&s_rew[0]);
        let rewind_guards = guards_vec(&s_rew[1]);
        let pre_guards = guards_vec(&s_pre[0]);

        let mut checks: BTreeMap<&'static str, bool> = BTreeMap::new();
        checks.insert("after_all_matches_rust_oracle", s_run[1] == sim.after_all);
        checks.insert("after_roundtrip_equals_initial", s_run[2] == s_run[0]);
        checks.insert("full_rewind_equals_forward_end", s_rew[0] == s_run[1]);
        checks.insert("oracle_first_violation_equals_expected", sim.first_violation == Some(meta.bad_tick));
        checks.insert("oracle_guards_before_fault_intact", sim.guards_before_fault_ok);
        checks.insert("oracle_post_guards_corrupted", sim.post_guards_corrupted);
        checks.insert("oracle_rewind_equals_pre_fault", sim.rewind_pre_ok);
        checks.insert("oracle_reverse_matches_initial", sim.reverse_ok);
        checks.insert("post_guards_corrupted", !guards_intact(&s_rew[0]));
        checks.insert("pre_guards_intact", guards_intact(&s_pre[0]));
        checks.insert("pre_state_matches_rust_oracle", s_pre[0] == sim.pre_state);
        checks.insert("rewind_guards_restored", guards_intact(&s_rew[1]) && rewind_guards == pre_guards);
        checks.insert("rewind_state_equals_pre_fault_prefix", s_rew[1] == s_pre[0]);
        checks.insert("rewind_ticks_equals_expected", rewind_ticks_txt == (TICKS - meta.bad_tick).to_string());
        checks.insert("roundtrip_flag_one", roundtrip_flag);
        checks.insert("roundtrip_returns_initial", s_run[0] == sim.initial && s_run[2] == sim.initial);
        let all_ok = checks.values().all(|v| *v);
        total_checks += checks.len();
        passed_checks += checks.values().filter(|v| **v).count();

        if oracle_h_pre != h_pre || oracle_h_all != h_all || oracle_h_init != h_init || oracle_h_rew_pre != h_rew_pre {
            return Err(format!("{}: internal oracle hash mismatch", meta.name));
        }
        let mut hashes: BTreeMap<&'static str, String> = BTreeMap::new();
        hashes.insert("after_all", h_all);
        hashes.insert("after_roundtrip", h_roundtrip);
        hashes.insert("initial", h_init);
        hashes.insert("pre_fault", h_pre);
        hashes.insert("rewind_all", h_rew_all);
        hashes.insert("rewind_pre_fault", h_rew_pre);
        let res = ScenarioResult {
            meta: meta.clone(),
            first_violation,
            pre_state: canonical(&s_pre[0]),
            post_guards,
            rewind_guards,
            hashes,
            checks,
            all_ok,
            run_ms: r_run.ms,
            prefix_ms: r_pre.ms,
            rewind_ms: r_rew.ms,
        };
        let tick_calls = 2 * TICKS as u64;
        total_ms += r_run.ms + r_pre.ms + r_rew.ms;
        total_tick_calls += tick_calls;
        println!(
            "{} {} · bad_tick {} · first_violation {} · rewind {} ticks · pre_sha256 {} · {} checks",
            if res.all_ok { "PASS" } else { "FAIL" },
            res.meta.name,
            res.meta.bad_tick,
            res.first_violation,
            TICKS - res.meta.bad_tick,
            res.hashes.get("pre_fault").unwrap(),
            res.checks.values().filter(|v| **v).count(),
        );
        results.push(res);
    }

    let all_ok = results.iter().all(|r| r.all_ok) && passed_checks == total_checks;
    let receipt = receipts_json(&results, total_checks, passed_checks);
    write_atomic(&o.out.join("receipts.json"), &receipt)?;

    let mut tim = String::from("{\n");
    tim.push_str("  \"spec\": \"revhypervisor-timings/0.2\",\n");
    tim.push_str(&format!("  \"ticks\": {TICKS},\n"));
    tim.push_str("  \"scenarios\": [\n");
    for (i, r) in results.iter().enumerate() {
        tim.push_str(&format!(
            "    {{\"name\": \"{}\", \"run_ms\": {:.3}, \"prefix_ms\": {:.3}, \"rewind_ms\": {:.3}, \"tick_calls\": {}}}",
            r.meta.name, r.run_ms, r.prefix_ms, r.rewind_ms, 2 * TICKS
        ));
        if i + 1 < results.len() { tim.push(','); }
        tim.push('\n');
    }
    tim.push_str("  ],\n");
    tim.push_str(&format!("  \"total_ms\": {:.3},\n", total_ms));
    tim.push_str(&format!("  \"total_tick_calls\": {total_tick_calls},\n"));
    tim.push_str(&format!("  \"ms_per_tick_incl_process_startup\": {:.4}\n", total_ms / total_tick_calls as f64));
    tim.push_str("}\n");
    write_atomic(&o.out.join("timings.json"), &tim)?;

    println!(
        "  state {} fields / {} B · tape {} B · full {} tick snapshots would be {} B ({}x)",
        STATE_FIELDS, STATE_FIELDS * 8, TAPE_BYTES, TICKS, SNAPSHOT_BYTES,
        SNAPSHOT_BYTES / TAPE_BYTES
    );
    println!(
        "  {} scenarios · {}/{} checks · {:.1} ms for {} tick calls (includes process startup)",
        results.len(), passed_checks, total_checks, total_ms, total_tick_calls
    );
    if !all_ok {
        return Err(format!("{} of {} checks failed — see {}", total_checks - passed_checks, total_checks, o.out.join("receipts.json").display()));
    }
    println!(
        "✓ hv_shell pass — {} scenarios · {} ticks · {} fields · rewind restores the pre-fault state bit-exact",
        results.len(), TICKS, STATE_FIELDS
    );
    Ok(())
}

fn cmd_status(args: &[String]) -> Result<(), String> {
    let o = parse_opts(args);
    let rp = o.out.join("receipts.json");
    let text = fs::read_to_string(&rp).map_err(|e| format!("read {}: {e}", rp.display()))?;
    if !text.contains(&format!("\"spec\": \"{RECEIPTS_SPEC}\"")) { return Err("receipts spec mismatch".into()); }
    if !text.contains("\"all_ok\": true") { return Err("receipts not all_ok".into()); }
    let metas = read_index(&o.out.join("scenarios/index.tsv"))?;
    println!("receipts {}", rp.display());
    println!("spec {RECEIPTS_SPEC} · ticks {TICKS} · tenants {TENANTS} · state {STATE_FIELDS} fields / {} B", STATE_FIELDS * 8);
    for m in &metas {
        let needle = format!("\"name\": \"{}\"", m.name);
        if !text.contains(&needle) { return Err(format!("missing scenario {} in receipts", m.name)); }
        println!("  {} · bad_tick {} · fault_ticks {:?}", m.name, m.bad_tick, m.fault_ticks);
    }
    if !text.contains(&format!("\"scenarios_passed\": {}", metas.len())) { return Err("scenarios_passed mismatch".into()); }
    println!("PASS status · {} scenarios · all_ok true", metas.len());
    Ok(())
}

fn cmd_verify(args: &[String]) -> Result<(), String> {
    let o = parse_opts(args);
    let rp = o.out.join("receipts.json");
    let text = fs::read_to_string(&rp).map_err(|e| format!("read {}: {e}", rp.display()))?;
    if !text.contains(&format!("\"spec\": \"{RECEIPTS_SPEC}\"")) { return Err("receipts spec mismatch".into()); }
    if !text.contains("\"all_ok\": true") { return Err("receipts all_ok is not true".into()); }
    let metas = read_index(&o.out.join("scenarios/index.tsv"))?;
    if !text.contains(&format!("\"scenarios_passed\": {}", metas.len())) { return Err("scenarios_passed mismatch".into()); }
    for meta in &metas {
        let rows = read_tape(&o.out.join("scenarios").join(&meta.name).join("tape.tsv"))?;
        if rows.len() != TICKS { return Err(format!("{}: tape length mismatch", meta.name)); }
        let sim = simulate(&rows, meta.bad_tick);
        if sim.first_violation != Some(meta.bad_tick) { return Err(format!("{}: oracle first violation mismatch", meta.name)); }
        if !sim.reverse_ok || !sim.rewind_pre_ok || !sim.guards_before_fault_ok || !sim.post_guards_corrupted {
            return Err(format!("{}: oracle property failed", meta.name));
        }
        let h_init = state_hash(&sim.initial);
        let h_pre = state_hash(&sim.pre_state);
        for needle in [
            format!("\"name\": \"{}\"", meta.name),
            format!("\"first_violation_tick\": {}", meta.bad_tick),
            format!("\"pre_fault\": \"{h_pre}\""),
            format!("\"rewind_pre_fault\": \"{h_pre}\""),
            format!("\"after_roundtrip\": \"{h_init}\""),
        ] {
            if !text.contains(&needle) {
                return Err(format!("{}: receipts missing `{needle}`", meta.name));
            }
        }
        println!("PASS verify {} · pre/rewind sha256 {} · oracle replay exact", meta.name, h_pre);
    }
    println!("✓ hv_shell verify pass — {} scenarios recomputed from tapes match receipts.json", metas.len());
    Ok(())
}

fn cmd_bench(args: &[String]) -> Result<(), String> {
    let o = parse_opts(args);
    let index_path = o.out.join("scenarios/index.tsv");
    let metas = read_index(&index_path)?;
    let tape_path = o.out.join("scenarios").join(&metas[0].name).join("tape.tsv");
    let rows = read_tape(&tape_path)?;
    let mut sink: i64 = 0;
    for _ in 0..10 {
        let mut st = INIT.to_vec();
        for r in &rows { apply_forward(&mut st, r); }
        for r in rows.iter().rev() { apply_inverse(&mut st, r); }
        sink ^= st[0] ^ st[guard_idx(3)];
    }
    let t0 = Instant::now();
    for _ in 0..o.iters {
        let mut st = INIT.to_vec();
        for r in &rows { apply_forward(&mut st, r); }
        for r in rows.iter().rev() { apply_inverse(&mut st, r); }
        sink ^= st[0] ^ st[STATE_FIELDS - 1] ^ st[guard_idx(3)];
    }
    let elapsed = t0.elapsed();
    let sink = std::hint::black_box(sink);
    let tick_calls = o.iters * (rows.len() as u64) * 2;
    let ns_per_tick = elapsed.as_nanos() as f64 / tick_calls as f64;
    let ticks_per_second = tick_calls as f64 * 1e9 / elapsed.as_nanos() as f64;
    let pass_us = elapsed.as_secs_f64() * 1e6 / o.iters as f64;
    let mut s = String::from("{\n");
    s.push_str("  \"spec\": \"revhypervisor-bench/0.2\",\n");
    s.push_str(&format!("  \"ticks_per_direction\": {TICKS},\n"));
    s.push_str("  \"ticks_per_pass\": 1024,\n");
    s.push_str(&format!("  \"passes\": {},\n", o.iters));
    s.push_str(&format!("  \"tick_calls\": {tick_calls},\n"));
    s.push_str(&format!("  \"elapsed_ns\": {},\n", elapsed.as_nanos()));
    s.push_str(&format!("  \"forward_plus_rewind_pass_us\": {:.3},\n", pass_us));
    s.push_str(&format!("  \"ns_per_tick\": {:.3},\n", ns_per_tick));
    s.push_str(&format!("  \"ticks_per_second\": {:.1},\n", ticks_per_second));
    s.push_str(&format!("  \"state_fields\": {STATE_FIELDS},\n"));
    s.push_str(&format!("  \"state_bits\": {STATE_BITS},\n"));
    s.push_str(&format!("  \"state_bytes\": {},\n", STATE_FIELDS * 8));
    s.push_str(&format!("  \"tape_bytes\": {TAPE_BYTES},\n"));
    s.push_str(&format!("  \"snapshot_bytes_for_all_ticks\": {SNAPSHOT_BYTES},\n"));
    s.push_str(&format!("  \"tape_to_snapshot_ratio\": \"{:.2}\",\n", SNAPSHOT_BYTES as f64 / TAPE_BYTES as f64));
    s.push_str(&format!("  \"sink\": {sink}\n"));
    s.push_str("}\n");
    write_atomic(&o.out.join("bench.json"), &s)?;
    println!(
        "PASS bench · {} passes · {} tick calls · {:.1} ticks/s · {:.2} ns/tick · pass {:.1} us",
        o.iters, tick_calls, ticks_per_second, ns_per_tick, pass_us
    );
    Ok(())
}

fn read_line_stream(s: &mut TcpStream) -> Result<String, String> {
    let mut buf: Vec<u8> = Vec::new();
    let mut b = [0u8; 1];
    loop {
        match s.read(&mut b) {
            Ok(0) => break,
            Ok(_) => {
                if b[0] == b'\n' { break; }
                if buf.len() > 4096 { return Err("rpc line too long".into()); }
                buf.push(b[0]);
            }
            Err(e) => return Err(format!("socket read: {e}")),
        }
    }
    Ok(String::from_utf8_lossy(&buf).trim().to_string())
}

fn rpc_guest(addr: SocketAddr, role: String) -> Result<u64, String> {
    let mut s = TcpStream::connect(addr).map_err(|e| format!("{role} connect: {e}"))?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(10)));
    s.write_all(format!("HELLO {role}\n").as_bytes()).map_err(|e| format!("{role} hello write: {e}"))?;
    let _ = s.flush();
    let mut bytes = ("HELLO ".len() + role.len() + 1) as u64;
    let launch = read_line_stream(&mut s)?;
    let lp: Vec<&str> = launch.split_whitespace().collect();
    if lp.len() != 3 || lp[0] != "launch" { return Err(format!("{role}: bad launch `{launch}`")); }
    let nonce = lp[1].to_string();
    let hash = lp[2].to_string();
    let report = format!("report {nonce} {hash}\n");
    s.write_all(report.as_bytes()).map_err(|e| format!("{role} report write: {e}"))?;
    let _ = s.flush();
    bytes += report.len() as u64;
    let rw = read_line_stream(&mut s)?;
    let rp: Vec<&str> = rw.split_whitespace().collect();
    if rp.len() != 3 || rp[0] != "rewind" || rp[1] != nonce {
        return Err(format!("{role}: bad rewind `{rw}`"));
    }
    let ack = format!("ack {nonce}\n");
    s.write_all(ack.as_bytes()).map_err(|e| format!("{role} ack write: {e}"))?;
    let _ = s.flush();
    bytes += ack.len() as u64;
    Ok(bytes)
}

fn cmd_rpc(args: &[String]) -> Result<(), String> {
    let o = parse_opts(args);
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("bind loopback: {e}"))?;
    let addr = listener.local_addr().map_err(|e| format!("local_addr: {e}"))?;
    let mut handles = Vec::new();
    for role in RPC_ROLES.iter() {
        let r = role.to_string();
        handles.push(thread::spawn(move || rpc_guest(addr, r)));
    }
    let mut streams: HashMap<String, TcpStream> = HashMap::new();
    for _ in 0..RPC_ROLES.len() {
        let (mut stream, _peer) = listener.accept().map_err(|e| format!("accept: {e}"))?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        let hello = read_line_stream(&mut stream)?;
        let hp: Vec<&str> = hello.split_whitespace().collect();
        if hp.len() != 2 || hp[0] != "HELLO" || !RPC_ROLES.contains(&hp[1]) {
            return Err(format!("bad hello `{hello}`"));
        }
        let role = hp[1].to_string();
        if streams.contains_key(&role) { return Err(format!("duplicate role {role}")); }
        streams.insert(role, stream);
    }
    let nonce = format!("rh2-{}", &sha256_hex(b"revhypervisor-rpc-v0.2")[..16]);
    let state_sha = state_hash(&INIT);
    let mut trace: Vec<(String, String, String)> = Vec::new();
    for role in RPC_ROLES.iter() {
        let s = streams.get_mut(*role).unwrap();
        let msg = format!("launch {nonce} {state_sha}\n");
        s.write_all(msg.as_bytes()).map_err(|e| format!("launch write to {role}: {e}"))?;
        let _ = s.flush();
        trace.push(("Host".into(), role.to_string(), "launch".into()));
    }
    for role in RPC_ROLES.iter() {
        let s = streams.get_mut(*role).unwrap();
        let line = read_line_stream(s)?;
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 3 || parts[0] != "report" || parts[1] != nonce || parts[2] != state_sha {
            return Err(format!("{role}: bad report `{line}`"));
        }
        trace.push((role.to_string(), "Host".into(), "report".into()));
    }
    for role in RPC_ROLES.iter() {
        let s = streams.get_mut(*role).unwrap();
        let msg = format!("rewind {nonce} plan=all:4\n");
        s.write_all(msg.as_bytes()).map_err(|e| format!("rewind write to {role}: {e}"))?;
        let _ = s.flush();
        trace.push(("Host".into(), role.to_string(), "rewind".into()));
    }
    for role in RPC_ROLES.iter() {
        let s = streams.get_mut(*role).unwrap();
        let line = read_line_stream(s)?;
        if !line.starts_with(&format!("ack {nonce}")) {
            return Err(format!("{role}: bad ack `{line}`"));
        }
    }
    let mut guest_bytes: u64 = 0;
    for h in handles {
        match h.join() {
            Ok(Ok(b)) => guest_bytes += b,
            Ok(Err(e)) => return Err(e),
            Err(_) => return Err("guest thread panicked".into()),
        }
    }
    if trace.len() != 12 { return Err(format!("trace has {} messages, expected 12", trace.len())); }
    let mut trace_text = String::new();
    for (from, to, label) in &trace {
        trace_text.push_str(&format!("{{\"from\":\"{from}\",\"to\":\"{to}\",\"label\":\"{label}\"}}\n"));
    }
    let trace_src = o.root.join("src/guest_rpc_trace.jsonl");
    write_atomic(&trace_src, &trace_text)?;
    write_atomic(&o.out.join("guest_rpc_trace.jsonl"), &trace_text)?;
    let mps_src = o.root.join("src/guest_rpc.mps");
    if mps_src.is_file() {
        let mps = fs::read_to_string(&mps_src).map_err(|e| format!("read mps: {e}"))?;
        write_atomic(&o.out.join("guest_rpc.mps"), &mps)?;
    }
    let log = format!(
        "live loopback TCP RPC · addr=127.0.0.1 (ephemeral port) · roles={} · messages={} · host_sha256={} · nonce={} · guest_bytes={}\n",
        RPC_ROLES.join(","), trace.len(), state_sha, nonce, guest_bytes
    );
    write_atomic(&o.out.join("logs/rpc.log"), &log)?;
    println!(
        "PASS rpc · live loopback TCP · 4 guests · 12 session messages · trace src/guest_rpc_trace.jsonl sha256 {}",
        sha256_hex(trace_text.as_bytes())
    );
    Ok(())
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn fuzz_legit_row(rng: &mut Rng, tick: usize, guest: usize) -> Row {
    let imms = [1i64, 2, 3, 5, 7, 9, 11, 17, 29];
    let imm = imms[rng.below(imms.len() as u64) as usize];
    let op = rng.below(13) as u32;
    let (opname, dst, src): (&str, usize, usize) = match op {
        0..=2 => {
            let d = rng.below(REGS as u64) as usize;
            let mut s = rng.below(REGS as u64) as usize;
            if s == d { s = (s + 1) % REGS; }
            (["xor_reg", "add_reg", "sub_reg"][op as usize], reg_idx(guest, d), reg_idx(guest, s))
        }
        3 => ("xor_imm", reg_idx(guest, rng.below(REGS as u64) as usize), 0),
        4 => ("add_imm", reg_idx(guest, rng.below(REGS as u64) as usize), 0),
        5 => ("sub_imm", reg_idx(guest, rng.below(REGS as u64) as usize), 0),
        6..=8 => {
            let r = rng.below(REGS as u64) as usize;
            let m = rng.below(7) as usize;
            (["xor_mem_reg", "add_mem_reg", "sub_mem_reg"][(op - 6) as usize], reg_idx(guest, r), mem_idx(guest, m))
        }
        9 => {
            let m = rng.below(7) as usize;
            let r = rng.below(REGS as u64) as usize;
            ("xor_reg_mem", mem_idx(guest, m), reg_idx(guest, r))
        }
        10 => {
            let m = rng.below(7) as usize;
            let r = rng.below(REGS as u64) as usize;
            ("add_reg_mem", mem_idx(guest, m), reg_idx(guest, r))
        }
        11 => ("xor_imm_mem", mem_idx(guest, rng.below(7) as usize), 0),
        _ => ("add_imm_mem", mem_idx(guest, rng.below(7) as usize), 0),
    };
    Row {
        tick, guest, opcode: opname.to_string(), dst, src, imm,
        role: "fuzz".into(), fault_kernel: None,
    }
}

fn tamper_row(r: &Row) -> Row {
    let mut x = r.clone();
    match r.opcode.as_str() {
        "add_reg" => x.opcode = "xor_reg".into(),
        "xor_reg" => x.opcode = "add_reg".into(),
        "sub_reg" => x.opcode = "add_reg".into(),
        "add_mem_reg" => x.opcode = "xor_mem_reg".into(),
        "xor_mem_reg" => x.opcode = "add_mem_reg".into(),
        "sub_mem_reg" => x.opcode = "xor_mem_reg".into(),
        "xor_reg_mem" => x.opcode = "add_reg_mem".into(),
        "add_reg_mem" => x.opcode = "xor_reg_mem".into(),
        "xor_imm" => x.imm = r.imm ^ 0x5a,
        "add_imm" => x.opcode = "sub_imm".into(),
        "sub_imm" => x.opcode = "add_imm".into(),
        "xor_imm_mem" => x.opcode = "add_imm_mem".into(),
        "add_imm_mem" => x.opcode = "xor_imm_mem".into(),
        _ => x.imm = x.imm.wrapping_add(1),
    }
    x
}

fn cmd_fuzz(args: &[String]) -> Result<(), String> {
    let o = parse_opts(args);
    let mut rng = Rng(o.seed | 1);
    let len = 64usize;
    let mut monitor_ok = 0u64;
    let mut roundtrip_ok = 0u64;
    let mut rewind_ok = 0u64;
    let mut tamper_ok = 0u64;
    let mut failures = 0usize;
    let mut digest_input = String::new();
    for case in 0..o.cases {
        let mut rows: Vec<Row> = Vec::with_capacity(len);
        for tick in 0..len {
            let guest = rng.below(TENANTS as u64) as usize;
            rows.push(fuzz_legit_row(&mut rng, tick, guest));
        }
        let bad = 1 + rng.below((len - 2) as u64) as usize;
        let acting = rng.below(TENANTS as u64) as usize;
        let mut target = rng.below(TENANTS as u64) as usize;
        if target == acting { target = (target + 1) % TENANTS; }
        let kind = rng.below(2);
        let imms = [1i64, 3, 5, 7, 11, 13];
        let imm = imms[rng.below(imms.len() as u64) as usize];
        let (op, dst, src) = if kind == 0 {
            ("fault_xor", mem_idx(target, 7), guard_idx(target))
        } else {
            ("fault_add_xor", reg_idx(target, 1), guard_idx(target))
        };
        rows[bad] = Row {
            tick: bad, guest: acting, opcode: op.to_string(), dst, src, imm,
            role: "fuzz_exploit".into(), fault_kernel: Some(format!("fuzz_fault_{case}_{bad}")),
        };
        let sim = simulate(&rows, bad);
        let m_ok = sim.first_violation == Some(bad) && sim.guards_before_fault_ok && sim.post_guards_corrupted;
        let r_ok = sim.reverse_ok;
        let w_ok = sim.rewind_pre_ok;
        let mut t_ok = false;
        for idx in 0..bad {
            let mut trows = rows.clone();
            let g = rows[idx].guest;
            trows[idx] = Row {
                tick: idx, guest: g, opcode: "add_imm".into(), dst: reg_idx(g, 0), src: 0,
                imm: 0x12345, role: "tamper".into(), fault_kernel: None,
            };
            let tsim = simulate(&trows, bad);
            if tsim.pre_state != sim.pre_state {
                t_ok = true;
                break;
            }
        }
        if m_ok { monitor_ok += 1; } else { failures += 1; }
        if r_ok { roundtrip_ok += 1; } else { failures += 1; }
        if w_ok { rewind_ok += 1; } else { failures += 1; }
        if t_ok { tamper_ok += 1; } else { failures += 1; }
        digest_input.push_str(&format!(
            "{}:{}:{}:{}:{}:{}:{}\n", case, bad, state_hash(&sim.pre_state), state_hash(&sim.after_all),
            m_ok, r_ok, w_ok && t_ok
        ));
    }
    let all_ok = failures == 0
        && monitor_ok == o.cases && roundtrip_ok == o.cases
        && rewind_ok == o.cases && tamper_ok == o.cases;
    let digest = sha256_hex(digest_input.as_bytes());
    let mut s = String::from("{\n");
    s.push_str("  \"spec\": \"revhypervisor-fuzz/0.2\",\n");
    s.push_str(&format!("  \"seed\": {},\n", o.seed));
    s.push_str(&format!("  \"cases\": {},\n", o.cases));
    s.push_str(&format!("  \"tape_ticks_per_case\": {len},\n"));
    s.push_str("  \"checks\": {\n");
    s.push_str(&format!(
        "    \"monitor\": {monitor_ok},\n    \"roundtrip\": {roundtrip_ok},\n    \"rewind\": {rewind_ok},\n    \"tamper\": {tamper_ok}\n"
    ));
    s.push_str("  },\n");
    s.push_str(&format!("  \"failures\": {failures},\n"));
    s.push_str(&format!("  \"digest_sha256\": \"{digest}\",\n"));
    s.push_str(&format!("  \"all_ok\": {}\n}}\n", bstr(all_ok)));
    write_atomic(&o.out.join("fuzz.json"), &s)?;
    if !all_ok { return Err(format!("fuzz failures {failures}")); }
    println!(
        "PASS fuzz · {} cases · seed {} · monitor/roundtrip/rewind/tamper {}/{} · digest {}",
        o.cases, o.seed, monitor_ok, o.cases, digest
    );
    Ok(())
}

fn main() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        "sha256 self-test"
    );
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 { usage(); }
    let res = match args[1].as_str() {
        "run" => cmd_run(&args[2..]),
        "status" => cmd_status(&args[2..]),
        "verify" => cmd_verify(&args[2..]),
        "bench" => cmd_bench(&args[2..]),
        "rpc" => cmd_rpc(&args[2..]),
        "fuzz" => cmd_fuzz(&args[2..]),
        "--help" | "-h" => usage(),
        other => {
            eprintln!("hv_shell: unknown command {other}");
            usage();
        }
    };
    if let Err(e) = res { die(&e); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn fields_and_init() {
        assert_eq!(FIELDS.len(), STATE_FIELDS);
        for t in 0..TENANTS {
            assert_eq!(INIT[guard_idx(t)], GUARD_VALUE);
        }
        assert!(guards_intact(&INIT));
        assert_eq!(fidx("am7"), Some(mem_idx(0, 7)));
        assert_eq!(fidx("gd"), Some(guard_idx(3)));
    }

    #[test]
    fn op_inverse_roundtrip() {
        let mk = |tick, guest, op: &str, dst, src, imm| Row {
            tick, guest, opcode: op.to_string(), dst, src, imm, role: "t".into(), fault_kernel: None,
        };
        let rows = vec![
            mk(0, 0, "add_reg", reg_idx(0, 1), reg_idx(0, 0), 0),
            mk(1, 0, "xor_imm", reg_idx(0, 2), 0, 0x55),
            mk(2, 0, "xor_reg_mem", mem_idx(0, 3), reg_idx(0, 1), 0),
            mk(3, 1, "fault_xor", mem_idx(0, 7), guard_idx(0), 1),
        ];
        let mut st = INIT.to_vec();
        for r in &rows { apply_forward(&mut st, r); }
        assert!(!guards_intact(&st));
        for r in rows.iter().rev() { apply_inverse(&mut st, r); }
        assert_eq!(st, INIT.to_vec());
    }

    #[test]
    fn simulate_detects_first_fault() {
        let mut rows: Vec<Row> = Vec::new();
        for t in 0..8 {
            rows.push(Row {
                tick: t, guest: t % 4, opcode: "add_imm".into(),
                dst: reg_idx(t % 4, 0), src: 0, imm: 1, role: "t".into(), fault_kernel: None,
            });
        }
        rows[5] = Row {
            tick: 5, guest: 1, opcode: "fault_xor".into(),
            dst: mem_idx(0, 7), src: guard_idx(0), imm: 1,
            role: "e".into(), fault_kernel: Some("f".into()),
        };
        let sim = simulate(&rows, 5);
        assert_eq!(sim.first_violation, Some(5));
        assert!(sim.guards_before_fault_ok);
        assert!(sim.post_guards_corrupted);
        assert!(sim.reverse_ok);
        assert!(sim.rewind_pre_ok);
    }

    #[test]
    fn fuzz_row_is_valid_and_reversible() {
        let mut rng = Rng(0x1234 | 1);
        let mut rows = Vec::new();
        for tick in 0..16 {
            rows.push(fuzz_legit_row(&mut rng, tick, tick % 4));
        }
        rows[11] = Row {
            tick: 11, guest: 2, opcode: "fault_add_xor".into(),
            dst: reg_idx(3, 1), src: guard_idx(3), imm: 7,
            role: "e".into(), fault_kernel: Some("f".into()),
        };
        let sim = simulate(&rows, 11);
        assert_eq!(sim.first_violation, Some(11));
        assert!(sim.reverse_ok && sim.rewind_pre_ok);
        assert!(sim.rewind_pre != sim.initial);
    }
}
