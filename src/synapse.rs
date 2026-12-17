//! synapse.rs — the S.Y.N.A.P.S.E. real-time swarm data plane.
//!
//! The port of synapse.py + its C++23 DPDK/NUMA/UDP blocks to native
//! Apple Silicon: pre-allocated fixed-size UDP ring buffers, CRC/token/
//! replay frame authentication, bounds sanitization, a fixed-point
//! reversible swarm core with instant rollback, and Metal GPU policy
//! dispatch. `examples/synapse_swarm.cy` declares the externs below; the
//! hot tick loop is allocation-free (measured with the global counting
//! allocator installed by main.rs).

use crate::gpu_rt::GpuRuntime;
use coyote::vm::{Val, Vm};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;
use std::net::{SocketAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

// ── allocation counter (Rust global allocator) ─────────────────────────
pub static ALLOC_COUNT: AtomicU64 = AtomicU64::new(0);
static COUNTING: AtomicBool = AtomicBool::new(false);

pub struct CountingAlloc;

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        System.alloc_zeroed(layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        System.realloc(ptr, layout, new_size)
    }
}

// ── wire format ────────────────────────────────────────────────────────
pub const AGENTS: usize = 16;
const FIELDS: usize = 64; // 16 agents × 4 channels (x, y, vx, vy)
const FRAME_LEN: usize = 148; // 20-byte header + 64 × i16 payload
const HDR_LEN: usize = 20;
const RING_CAP: usize = 64;
const FLOW_WINDOW: u64 = 8;
const TOKEN: u32 = 0x5359_4E41; // "SYNA"
const MAGIC: [u8; 2] = *b"SY";
const VERSION: u8 = 1;
const KIND_TELEMETRY: u8 = 0;
const KIND_ACTUATION: u8 = 1;
const SENSOR_BOUND: i32 = 2048; // Q8.8 fixed point: ±8.0 world units
/// Reversible swarm core state: per drone x, y, vx, vy (Q8.8), 4×AGENTS words.
const STATE_WORDS: usize = AGENTS * 4;

#[inline]
fn put_u32(buf: &mut [u8; FRAME_LEN], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

#[inline]
fn get_u32(buf: &[u8; FRAME_LEN], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn crc_update(mut crc: u32, data: &[u8]) -> u32 {
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320u32 & mask);
        }
    }
    crc
}

/// CRC32 over header[0..16] and payload[20..148] (the 4 CRC bytes at
/// offset 16 are excluded).
fn frame_crc(buf: &[u8; FRAME_LEN]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    crc = crc_update(crc, &buf[0..16]);
    crc = crc_update(crc, &buf[HDR_LEN..FRAME_LEN]);
    !crc
}

// ── reversible fixed-point swarm core (mirror of `.cy` swarm_step) ─────
// State layout: [x0..x15, y0..y15, vx0..vx15, vy0..vy15], Q8.8 fixed point.
// Signed right shift by 8 (Q8.8 force gain); mirrors `.cy` kick8.
#[inline]
fn ashr8(x: i64) -> i64 {
    let sign = ((x as u64) >> 63) as i64;
    let mask = 0i64.wrapping_sub(sign.wrapping_shl(8));
    (((x as u64) >> 8) as i64) | mask
}

// Harmonic repulsive potential field U = sum_{i<j} ||p_i - p_j||^2:
// F_i = sum_{j != i} (p_i - p_j) = 16*p_i - sum_j p_j. Symplectic Euler:
// v += F >> 8, then p += v. Mirrors `.cy` swarm_step bit-for-bit.
#[inline]
fn mirror_step(state: &mut [i64; STATE_WORDS], valid: i64) {
    if valid != 1 {
        return;
    }
    let (mut sx, mut sy) = (0i64, 0i64);
    for i in 0..AGENTS {
        sx = sx.wrapping_add(state[i]);
        sy = sy.wrapping_add(state[AGENTS + i]);
    }
    for i in 0..AGENTS {
        let spread_x = state[i].wrapping_shl(4).wrapping_sub(sx);
        let spread_y = state[AGENTS + i].wrapping_shl(4).wrapping_sub(sy);
        state[2 * AGENTS + i] = state[2 * AGENTS + i].wrapping_add(ashr8(spread_x));
        state[3 * AGENTS + i] = state[3 * AGENTS + i].wrapping_add(ashr8(spread_y));
    }
    for i in 0..AGENTS {
        state[i] = state[i].wrapping_add(state[2 * AGENTS + i]);
        state[AGENTS + i] = state[AGENTS + i].wrapping_add(state[3 * AGENTS + i]);
    }
}

#[inline]
fn mirror_step_inv(state: &mut [i64; STATE_WORDS], valid: i64) {
    if valid != 1 {
        return;
    }
    for i in 0..AGENTS {
        state[i] = state[i].wrapping_sub(state[2 * AGENTS + i]);
        state[AGENTS + i] = state[AGENTS + i].wrapping_sub(state[3 * AGENTS + i]);
    }
    let (mut sx, mut sy) = (0i64, 0i64);
    for i in 0..AGENTS {
        sx = sx.wrapping_add(state[i]);
        sy = sy.wrapping_add(state[AGENTS + i]);
    }
    for i in 0..AGENTS {
        let spread_x = state[i].wrapping_shl(4).wrapping_sub(sx);
        let spread_y = state[AGENTS + i].wrapping_shl(4).wrapping_sub(sy);
        state[2 * AGENTS + i] = state[2 * AGENTS + i].wrapping_sub(ashr8(spread_x));
        state[3 * AGENTS + i] = state[3 * AGENTS + i].wrapping_sub(ashr8(spread_y));
    }
}

// ── frame validation / sanitization ────────────────────────────────────
enum Telemetry {
    Reject,
    Accept {
        tick: i64,
        inputs: [f32; FIELDS],
        sanitized: bool,
    },
}

#[inline]
fn check_telemetry(buf: &[u8; FRAME_LEN], len: usize, last_tick: i64) -> Telemetry {
    if len != FRAME_LEN {
        return Telemetry::Reject;
    }
    if buf[0] != MAGIC[0] || buf[1] != MAGIC[1] || buf[2] != VERSION || buf[3] != KIND_TELEMETRY {
        return Telemetry::Reject;
    }
    if get_u32(buf, 8) != TOKEN {
        return Telemetry::Reject;
    }
    if frame_crc(buf) != get_u32(buf, 16) {
        return Telemetry::Reject;
    }
    let tick = get_u32(buf, 4) as i64;
    if tick <= last_tick {
        return Telemetry::Reject;
    }
    let mut inputs = [0f32; FIELDS];
    let mut sanitized = false;
    for idx in 0..FIELDS {
        let off = HDR_LEN + idx * 2;
        let raw = i16::from_le_bytes([buf[off], buf[off + 1]]);
        let mut q = raw as i32;
        if q < -SENSOR_BOUND || q > SENSOR_BOUND {
            q = 0;
            sanitized = true;
        }
        inputs[idx] = q as f32 / 256.0;
    }
    Telemetry::Accept {
        tick,
        inputs,
        sanitized,
    }
}

#[inline]
fn valid_actuation(buf: &[u8; FRAME_LEN], len: usize) -> bool {
    if len != FRAME_LEN {
        return false;
    }
    if buf[0] != MAGIC[0] || buf[1] != MAGIC[1] || buf[2] != VERSION || buf[3] != KIND_ACTUATION {
        return false;
    }
    if get_u32(buf, 8) != TOKEN {
        return false;
    }
    if frame_crc(buf) != get_u32(buf, 16) {
        return false;
    }
    let mut ok = true;
    for idx in 0..FIELDS {
        let off = HDR_LEN + idx * 2;
        let q = i16::from_le_bytes([buf[off], buf[off + 1]]) as i32;
        if q < -SENSOR_BOUND || q > SENSOR_BOUND {
            ok = false;
            break;
        }
    }
    ok
}

// ── deterministic telemetry feeder ─────────────────────────────────────
/// Build one telemetry frame. `attack` is `i % attack_mod` (or 999 for
/// clean traffic): 2 = out-of-bounds sensor, 3 = bad CRC, 5 = bad token,
/// 7 = truncated datagram, 9 = replayed tick. Returns (len, accepted).
fn build_telemetry(
    i: u32,
    attack: u64,
    last_valid_tick: u32,
    buf: &mut [u8; FRAME_LEN],
) -> (usize, bool) {
    let ii = i as i32;
    for idx in 0..FIELDS {
        let agent = (idx / 4) as i32;
        let ch = idx % 4;
        let mut q = match ch {
            0 => ((agent * 173 + ii * 7) % 1536) - 768,
            1 => ((agent * 97 + ii * 5 + 512) % 1024) - 512,
            2 => ((ii * 11 + agent * 31) % 512) - 256,
            _ => ((ii * 13 + agent * 17 + 256) % 512) - 256,
        };
        if attack == 2 && idx < 16 {
            q = if idx % 2 == 0 { 32767 } else { -32768 };
        }
        let q16 = q as i16;
        let off = HDR_LEN + idx * 2;
        buf[off] = (q16 as u16 & 0xFF) as u8;
        buf[off + 1] = ((q16 as u16 >> 8) & 0xFF) as u8;
    }
    buf[0] = MAGIC[0];
    buf[1] = MAGIC[1];
    buf[2] = VERSION;
    buf[3] = KIND_TELEMETRY;
    let tick = if attack == 9 { last_valid_tick } else { i };
    put_u32(buf, 4, tick);
    let tok = if attack == 5 { TOKEN ^ 0x0000_FFFF } else { TOKEN };
    put_u32(buf, 8, tok);
    put_u32(buf, 12, i);
    put_u32(buf, 16, 0);
    let crc = frame_crc(buf);
    put_u32(buf, 16, crc);
    // corrupt the payload after the CRC was sealed so the CRC check fails
    if attack == 3 {
        buf[HDR_LEN + 7] ^= 0xFF;
    }
    let len = if attack == 7 { FRAME_LEN / 2 } else { FRAME_LEN };
    let accepted = !(attack == 3 || attack == 5 || attack == 7 || attack == 9);
    (len, accepted)
}

struct Shared {
    consumed: AtomicU64,
    sent: AtomicU64,
    tx_sent: AtomicU64,
    tx_ok: AtomicU64,
    tx_bad: AtomicU64,
    feeder_err: AtomicU64,
    feeder_ready: AtomicBool,
    sink_ready: AtomicBool,
    stop: AtomicBool,
}

fn feeder_loop(
    sock: UdpSocket,
    dst: SocketAddr,
    shared: Arc<Shared>,
    ticks: u64,
    attack_mod: u64,
) {
    shared.feeder_ready.store(true, Ordering::SeqCst);
    let mut buf = [0u8; FRAME_LEN];
    let mut last_valid_tick: u32 = 0;
    for i in 0..ticks {
        while i.saturating_sub(shared.consumed.load(Ordering::Relaxed)) >= FLOW_WINDOW {
            if shared.stop.load(Ordering::Relaxed) {
                return;
            }
            std::thread::sleep(Duration::from_micros(20));
        }
        if shared.stop.load(Ordering::Relaxed) {
            return;
        }
        let attack = if attack_mod > 0 {
            i % attack_mod
        } else {
            999
        };
        let (len, accepted) = build_telemetry(i as u32, attack, last_valid_tick, &mut buf);
        let mut sent_ok = false;
        for _ in 0..100_000 {
            match sock.send_to(&buf[..len], dst) {
                Ok(n) if n == len => {
                    sent_ok = true;
                    break;
                }
                Ok(_) => {}
                Err(_) => {
                    if shared.stop.load(Ordering::Relaxed) {
                        return;
                    }
                }
            }
            std::thread::yield_now();
        }
        if !sent_ok {
            shared.feeder_err.store(1, Ordering::Relaxed);
            return;
        }
        if accepted {
            last_valid_tick = i as u32;
        }
        shared.sent.fetch_add(1, Ordering::Relaxed);
    }
}

fn sink_loop(sock: UdpSocket, shared: Arc<Shared>, expect: u64) {
    shared.sink_ready.store(true, Ordering::SeqCst);
    let mut buf = [0u8; FRAME_LEN];
    let mut stalled_since: Option<Instant> = None;
    loop {
        let mut got_any = false;
        loop {
            match sock.recv_from(&mut buf) {
                Ok((n, _)) => {
                    got_any = true;
                    if n == FRAME_LEN && valid_actuation(&buf, n) {
                        shared.tx_ok.fetch_add(1, Ordering::Relaxed);
                    } else {
                        shared.tx_bad.fetch_add(1, Ordering::Relaxed);
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    shared.tx_bad.fetch_add(1, Ordering::Relaxed);
                    break;
                }
            }
        }
        if shared.tx_ok.load(Ordering::Relaxed) + shared.tx_bad.load(Ordering::Relaxed) >= expect {
            break;
        }
        if shared.stop.load(Ordering::Relaxed) && !got_any {
            match stalled_since {
                Some(t) if t.elapsed().as_millis() > 200 => break,
                Some(_) => {}
                None => stalled_since = Some(Instant::now()),
            }
        } else if got_any {
            stalled_since = None;
        }
        std::thread::yield_now();
    }
}

// ── actuation outflow ──────────────────────────────────────────────────
#[inline]
fn send_actuation(
    tx: &UdpSocket,
    dst: SocketAddr,
    shared: &Shared,
    tick: u32,
    seq: u32,
    y: &[f32; FIELDS],
) -> Result<(), String> {
    let mut buf = [0u8; FRAME_LEN];
    for idx in 0..FIELDS {
        let v = y[idx];
        let q = if v.is_nan() {
            0i32
        } else {
            ((v.clamp(-8.0, 8.0) * 256.0).round() as i32).clamp(-SENSOR_BOUND, SENSOR_BOUND)
        };
        let q16 = q as i16;
        let off = HDR_LEN + idx * 2;
        buf[off] = (q16 as u16 & 0xFF) as u8;
        buf[off + 1] = ((q16 as u16 >> 8) & 0xFF) as u8;
    }
    buf[0] = MAGIC[0];
    buf[1] = MAGIC[1];
    buf[2] = VERSION;
    buf[3] = KIND_ACTUATION;
    put_u32(&mut buf, 4, tick);
    put_u32(&mut buf, 8, TOKEN);
    put_u32(&mut buf, 12, seq);
    put_u32(&mut buf, 16, 0);
    let crc = frame_crc(&buf);
    put_u32(&mut buf, 16, crc);
    for _ in 0..200_000 {
        match tx.send_to(&buf, dst) {
            Ok(n) if n == FRAME_LEN => {
                shared.tx_sent.fetch_add(1, Ordering::Relaxed);
                return Ok(());
            }
            Ok(_) => {}
            Err(ref e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(ref e) => {
                if shared.stop.load(Ordering::Relaxed) {
                    return Err(format!("synapse: tx send: {e}"));
                }
            }
        }
        std::thread::yield_now();
    }
    Err("synapse: tx send stalled".into())
}

// ── world state ────────────────────────────────────────────────────────
struct World {
    rx: UdpSocket,
    tx: UdpSocket,
    sink: Option<UdpSocket>,
    rx_addr: SocketAddr,
    tx_addr: SocketAddr,
    shared: Arc<Shared>,
    gpu: GpuRuntime,
    in_port: String,
    ticks: u64,
    attack_mod: u64,
    ring: [[u8; FRAME_LEN]; RING_CAP],
    ring_lens: [usize; RING_CAP],
    ring_head: usize,
    ring_tail: usize,
    ring_len: usize,
    lat_ns: Vec<u64>,
    rx_valid: u64,
    rx_sanitized: u64,
    rx_rejected: u64,
    rollbacks: u64,
    policy_calls: u64,
    hot_loop_allocs: u64,
    elapsed_s: f64,
    p50_ns: u64,
    p99_ns: u64,
    max_ns: u64,
    feeder: Option<std::thread::JoinHandle<()>>,
    sinker: Option<std::thread::JoinHandle<()>>,
    error: Option<String>,
}

thread_local! {
    static SOURCE: RefCell<Option<PathBuf>> = RefCell::new(None);
    static WORLD: RefCell<Option<World>> = RefCell::new(None);
}

fn load_gpu_policy(path: &Path) -> Result<(GpuRuntime, String), String> {
    let (src, ast) = coyote::parser::parse_file(path).map_err(|d| d.to_string())?;
    let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
    let tp = ck
        .ane
        .iter()
        .find_map(|(n, p)| if n == "policy_gpu" { Some(p) } else { None })
        .ok_or("synapse: source has no `gpu fn policy_gpu`")?;
    let out = crate::gpu_emit::emit(&src, "policy_gpu", tp)?;
    let in_port = out
        .inputs
        .first()
        .ok_or("synapse: policy_gpu has no input port")?
        .0
        .clone();
    let gpu = GpuRuntime::load(tp, "policy_gpu", &out, None)?;
    Ok((gpu, in_port))
}

fn open_world(ticks: i64, attack_mod: i64) -> Result<(), String> {
    if ticks <= 0 || ticks > 1_000_000 {
        return Err(format!("ticks out of range: {ticks}"));
    }
    let ticks = ticks as u64;
    let attack_mod = attack_mod.max(0) as u64;
    let source = SOURCE
        .with(|s| s.borrow().clone())
        .ok_or("synapse: no source path bound")?;
    let (gpu, in_port) = load_gpu_policy(&source)?;

    let rx = UdpSocket::bind("127.0.0.1:0").map_err(|e| format!("synapse: rx bind: {e}"))?;
    rx.set_nonblocking(true)
        .map_err(|e| format!("synapse: rx nonblocking: {e}"))?;
    let rx_addr = rx.local_addr().map_err(|e| format!("synapse: rx addr: {e}"))?;
    let tx = UdpSocket::bind("127.0.0.1:0").map_err(|e| format!("synapse: tx bind: {e}"))?;
    tx.set_nonblocking(true)
        .map_err(|e| format!("synapse: tx nonblocking: {e}"))?;
    let sink = UdpSocket::bind("127.0.0.1:0").map_err(|e| format!("synapse: sink bind: {e}"))?;
    sink.set_nonblocking(true)
        .map_err(|e| format!("synapse: sink nonblocking: {e}"))?;
    let tx_addr = sink.local_addr().map_err(|e| format!("synapse: sink addr: {e}"))?;

    let shared = Arc::new(Shared {
        consumed: AtomicU64::new(0),
        sent: AtomicU64::new(0),
        tx_sent: AtomicU64::new(0),
        tx_ok: AtomicU64::new(0),
        tx_bad: AtomicU64::new(0),
        feeder_err: AtomicU64::new(0),
        feeder_ready: AtomicBool::new(false),
        sink_ready: AtomicBool::new(false),
        stop: AtomicBool::new(false),
    });

    let lat_ns = vec![0u64; ticks as usize];
    let world = World {
        rx,
        tx,
        sink: Some(sink),
        rx_addr,
        tx_addr,
        shared,
        gpu,
        in_port,
        ticks,
        attack_mod,
        ring: [[0u8; FRAME_LEN]; RING_CAP],
        ring_lens: [0usize; RING_CAP],
        ring_head: 0,
        ring_tail: 0,
        ring_len: 0,
        lat_ns,
        rx_valid: 0,
        rx_sanitized: 0,
        rx_rejected: 0,
        rollbacks: 0,
        policy_calls: 0,
        hot_loop_allocs: 0,
        elapsed_s: 0.0,
        p50_ns: 0,
        p99_ns: 0,
        max_ns: 0,
        feeder: None,
        sinker: None,
        error: None,
    };
    WORLD.with(|cell| *cell.borrow_mut() = Some(world));
    Ok(())
}

fn run_hot_loop() -> Result<i64, String> {
    WORLD.with(|cell| {
        let mut guard = cell.borrow_mut();
        let w = guard.as_mut().ok_or("synapse: world not open")?;
        w.error = None;
        let ticks = w.ticks;
        let attack_mod = w.attack_mod;

        // spawn feeder + sink before arming the allocator counter
        w.shared.stop.store(false, Ordering::SeqCst);
        w.shared.consumed.store(0, Ordering::Relaxed);
        w.shared.sent.store(0, Ordering::Relaxed);
        w.shared.tx_sent.store(0, Ordering::Relaxed);
        w.shared.tx_ok.store(0, Ordering::Relaxed);
        w.shared.tx_bad.store(0, Ordering::Relaxed);
        w.shared.feeder_err.store(0, Ordering::Relaxed);
        w.shared.feeder_ready.store(false, Ordering::SeqCst);
        w.shared.sink_ready.store(false, Ordering::SeqCst);

        let feeder_sock =
            UdpSocket::bind("127.0.0.1:0").map_err(|e| format!("synapse: feeder bind: {e}"))?;
        let rx_addr = w.rx_addr;
        let shared_f = w.shared.clone();
        let feeder = std::thread::Builder::new()
            .name("synapse-feeder".into())
            .spawn(move || feeder_loop(feeder_sock, rx_addr, shared_f, ticks, attack_mod))
            .map_err(|e| format!("synapse: spawn feeder: {e}"))?;
        let sink_sock = w
            .sink
            .take()
            .ok_or("synapse: sink socket already taken")?;
        let shared_s = w.shared.clone();
        let sinker = std::thread::Builder::new()
            .name("synapse-sink".into())
            .spawn(move || sink_loop(sink_sock, shared_s, ticks))
            .map_err(|e| format!("synapse: spawn sink: {e}"))?;
        w.feeder = Some(feeder);
        w.sinker = Some(sinker);

        let ready0 = Instant::now();
        while !(w.shared.feeder_ready.load(Ordering::SeqCst)
            && w.shared.sink_ready.load(Ordering::SeqCst))
        {
            if ready0.elapsed().as_secs_f64() > 2.0 {
                w.shared.stop.store(true, Ordering::SeqCst);
                return Err("synapse: feeder/sink thread did not start".into());
            }
            std::thread::sleep(Duration::from_micros(50));
        }

        // warm the Metal pipeline so the first measured tick is not a
        // shader/command-buffer cold start
        let zeros = [0f32; FIELDS];
        let mut warm = [0f32; FIELDS];
        w.gpu
            .eval_in_place(&w.in_port, &zeros, &mut warm)
            .map_err(|e| format!("synapse: policy warmup: {e}"))?;
        w.gpu
            .eval_in_place(&w.in_port, &zeros, &mut warm)
            .map_err(|e| format!("synapse: policy warmup: {e}"))?;

        let mut state = [0i64; STATE_WORDS];
        for (a, slot) in state.iter_mut().enumerate() {
            *slot = 0x0102_0304_0506_0708i64
                .wrapping_mul(a as i64 + 1)
                ^ 0x1111_2222_3333_4444;
        }
        let mut last_tick: i64 = -1;
        let mut y_out = [0f32; FIELDS];
        let mut err: Option<String> = None;

        COUNTING.store(true, Ordering::SeqCst);
        let alloc0 = ALLOC_COUNT.load(Ordering::Relaxed);
        let t_start = Instant::now();
        for i in 0..ticks as usize {
            // ── ingest: pop one frame from the preallocated ring ──
            let mut frame = [0u8; FRAME_LEN];
            let mut flen = 0usize;
            let wait0 = Instant::now();
            loop {
                if w.ring_len > 0 {
                    frame = w.ring[w.ring_head];
                    flen = w.ring_lens[w.ring_head];
                    w.ring_head = (w.ring_head + 1) % RING_CAP;
                    w.ring_len -= 1;
                    break;
                }
                let mut tmp = [0u8; FRAME_LEN];
                loop {
                    match w.rx.recv_from(&mut tmp) {
                        Ok((n, _)) => {
                            let take = n.min(FRAME_LEN);
                            let tail = w.ring_tail;
                            w.ring[tail] = [0u8; FRAME_LEN];
                            w.ring[tail][..take].copy_from_slice(&tmp[..take]);
                            w.ring_lens[tail] = take;
                            w.ring_tail = (tail + 1) % RING_CAP;
                            w.ring_len += 1;
                            if w.ring_len >= RING_CAP {
                                break;
                            }
                        }
                        Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                        Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                }
                if w.ring_len > 0 {
                    continue;
                }
                if w.shared.feeder_err.load(Ordering::Relaxed) != 0 {
                    err = Some("synapse: feeder send failed".into());
                    break;
                }
                if wait0.elapsed().as_secs_f64() > 5.0 {
                    err = Some(format!("synapse: timeout waiting for telemetry at tick {i}"));
                    break;
                }
                std::thread::sleep(Duration::from_micros(20));
            }
            if err.is_some() {
                break;
            }
            w.shared.consumed.fetch_add(1, Ordering::Relaxed);

            // ── tick actuation measurement window ──
            let t0 = Instant::now();
            match check_telemetry(&frame, flen, last_tick) {
                Telemetry::Reject => {
                    w.rx_rejected += 1;
                    // instant rollback of a tentative update on local copy
                    let mut trial = state;
                    mirror_step(&mut trial, 1);
                    mirror_step_inv(&mut trial, 1);
                    if trial != state {
                        err = Some(format!("synapse: rollback mismatch at tick {i}"));
                        break;
                    }
                    w.rollbacks += 1;
                    // fail-safe hold: zero motor/attitude command
                    let zero_cmd = [0f32; FIELDS];
                    if let Err(e) = send_actuation(
                        &w.tx,
                        w.tx_addr,
                        &w.shared,
                        i as u32,
                        i as u32,
                        &zero_cmd,
                    ) {
                        err = Some(e);
                        break;
                    }
                }
                Telemetry::Accept {
                    tick,
                    inputs,
                    sanitized,
                } => {
                    if sanitized {
                        w.rx_sanitized += 1;
                        mirror_step(&mut state, 0);
                    } else {
                        w.rx_valid += 1;
                        mirror_step(&mut state, 1);
                    }
                    last_tick = tick;
                    if let Err(e) = w.gpu.eval_in_place(&w.in_port, &inputs, &mut y_out) {
                        err = Some(format!("synapse: policy: {e}"));
                        break;
                    }
                    w.policy_calls += 1;
                    if let Err(e) = send_actuation(
                        &w.tx,
                        w.tx_addr,
                        &w.shared,
                        tick as u32,
                        i as u32,
                        &y_out,
                    ) {
                        err = Some(e);
                        break;
                    }
                }
            }
            w.lat_ns[i] = t0.elapsed().as_nanos() as u64;
        }
        let elapsed_s = t_start.elapsed().as_secs_f64();
        let alloc1 = ALLOC_COUNT.load(Ordering::Relaxed);
        COUNTING.store(false, Ordering::SeqCst);
        w.hot_loop_allocs = alloc1.saturating_sub(alloc0);
        w.elapsed_s = elapsed_s;

        // stop and join the helper threads, then audit their counts
        w.shared.stop.store(true, Ordering::SeqCst);
        if let Some(h) = w.feeder.take() {
            let _ = h.join();
        }
        if let Some(h) = w.sinker.take() {
            let _ = h.join();
        }
        let tx_sent = w.shared.tx_sent.load(Ordering::Relaxed);
        let tx_ok = w.shared.tx_ok.load(Ordering::Relaxed);
        let tx_bad = w.shared.tx_bad.load(Ordering::Relaxed);
        let sent = w.shared.sent.load(Ordering::Relaxed);
        let consumed = w.shared.consumed.load(Ordering::Relaxed);

        if err.is_none() {
            if tx_sent != ticks || consumed != ticks || sent != ticks {
                err = Some(format!(
                    "synapse: flow accounting mismatch sent={sent} consumed={consumed} tx_sent={tx_sent} ticks={ticks}"
                ));
            } else if tx_ok != ticks || tx_bad != 0 {
                err = Some(format!(
                    "synapse: actuation sink audit failed tx_ok={tx_ok} tx_bad={tx_bad} ticks={ticks}"
                ));
            }
        }
        if let Some(e) = err {
            w.error = Some(e.clone());
            return Err(e);
        }
        let n = ticks as usize;
        w.lat_ns[..n].sort_unstable();
        w.p50_ns = w.lat_ns[(n - 1) * 50 / 100];
        w.p99_ns = w.lat_ns[(n - 1) * 99 / 100];
        w.max_ns = w.lat_ns[n - 1];
        Ok(ticks as i64)
    })
}

fn report_string() -> String {
    WORLD.with(|cell| {
        let guard = cell.borrow();
        let Some(w) = guard.as_ref() else {
            return "status=error error=no_world".into();
        };
        if let Some(e) = &w.error {
            return format!("status=error error=\"{e}\"");
        }
        let n = w.ticks as f64;
        let elapsed = w.elapsed_s.max(1e-9);
        format!(
            "status=ok ticks={} rx_valid={} rx_sanitized={} rx_rejected={} rollbacks={} policy_calls={} tx_sent={} tx_valid={} tx_bad={} hot_loop_allocs={} p50_ms={:.6} p99_ms={:.6} max_ms={:.6} elapsed_ms={:.3} udp_rx_pps={:.1} udp_tx_pps={:.1} gpu_port={}",
            w.ticks,
            w.rx_valid,
            w.rx_sanitized,
            w.rx_rejected,
            w.rollbacks,
            w.policy_calls,
            w.shared.tx_sent.load(Ordering::Relaxed),
            w.shared.tx_ok.load(Ordering::Relaxed),
            w.shared.tx_bad.load(Ordering::Relaxed),
            w.hot_loop_allocs,
            w.p50_ns as f64 / 1e6,
            w.p99_ns as f64 / 1e6,
            w.max_ns as f64 / 1e6,
            w.elapsed_s * 1000.0,
            n / elapsed,
            n / elapsed,
            w.in_port,
        )
    })
}

// ── extern surface ─────────────────────────────────────────────────────
fn arg_i64(args: &[Val], i: usize) -> Result<i64, String> {
    match args.get(i) {
        Some(Val::I(v)) => Ok(*v),
        _ => Err(format!("synapse: arg {i} expects i64")),
    }
}

fn arg_vec_i64(args: &[Val], i: usize) -> Result<Vec<i64>, String> {
    match args.get(i) {
        Some(Val::V(v)) => v
            .borrow()
            .iter()
            .map(|x| match x {
                Val::I(n) => Ok(*n),
                _ => Err(format!("synapse: arg {i} vec expects [i64]")),
            })
            .collect(),
        _ => Err(format!("synapse: arg {i} expects [i64]")),
    }
}

pub fn bind_all(vm: &mut Vm, source: Option<&Path>) {
    SOURCE.with(|s| *s.borrow_mut() = source.map(|p| p.to_path_buf()));

    vm.bind_extern("syn_open", |args| {
        let ticks = arg_i64(args, 0)?;
        let attack_mod = arg_i64(args, 1)?;
        match open_world(ticks, attack_mod) {
            Ok(()) => Ok(Val::I(0)),
            Err(e) => {
                eprintln!("synapse: open: {e}");
                Ok(Val::I(-1))
            }
        }
    });

    // syn_mirror(words: [i64], valid: i64) -> [i64]
    // one reversible potential-field swarm step, used by the `.cy` parity check
    vm.bind_extern("syn_mirror", |args| {
        let words = arg_vec_i64(args, 0)?;
        let valid = arg_i64(args, 1)?;
        if words.len() != STATE_WORDS {
            return Err(format!("synapse: syn_mirror wants {STATE_WORDS} words"));
        }
        let mut state = [0i64; STATE_WORDS];
        state.copy_from_slice(&words);
        mirror_step(&mut state, valid);
        let out: Vec<Val> = state.iter().map(|&v| Val::I(v)).collect();
        Ok(Val::V(Rc::new(RefCell::new(out))))
    });

    vm.bind_extern("syn_hot_loop", |_args| match run_hot_loop() {
        Ok(n) => Ok(Val::I(n)),
        Err(e) => {
            eprintln!("synapse: hot_loop: {e}");
            Ok(Val::I(-1))
        }
    });

    vm.bind_extern("syn_report", |_args| {
        Ok(Val::S(Rc::from(report_string().as_str())))
    });
}
