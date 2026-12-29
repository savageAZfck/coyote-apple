// sealed-inference protocol library.
//
// Pure Rust. No Python, no external crypto service. Yao garbled circuits
// over emitted NOT/CNOT/Toffoli netlists, with fresh OS-random labels,
// point-and-permute colour bits, forward and backward tables, and real
// 1-of-2 Chou-Orlandi oblivious transfer over Ristretto255.

use curve25519_dalek::constants::RISTRETTO_BASEPOINT_POINT;
use curve25519_dalek::ristretto::{CompressedRistretto, RistrettoPoint};
use curve25519_dalek::scalar::Scalar;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Write};
use std::sync::OnceLock;

pub const LABEL_LEN: usize = 16;
pub type Label = [u8; LABEL_LEN];
pub const PROTOCOL_VERSION: u8 = 2;
pub const FRAME_MAGIC: [u8; 2] = *b"SI";
pub const MAX_MSG_BYTES: usize = 128 * 1024 * 1024;
pub const PROTOCOL_NAME: &str = "sealed-inference-v2";

// ---------------------------------------------------------------------------
// hash / hex / random
// ---------------------------------------------------------------------------

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    let d = h.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&d);
    out
}

pub fn sha256_file(path: &std::path::Path) -> Result<[u8; 32], String> {
    let mut f = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).map_err(|e| format!("read {}: {e}", path.display()))?;
    Ok(sha256(&buf))
}

pub fn hex(data: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(data.len() * 2);
    for b in data {
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 15) as usize] as char);
    }
    s
}

pub fn unhex(s: &str) -> Result<Vec<u8>, String> {
    let t = s.trim();
    if t.len() % 2 != 0 {
        return Err("odd hex length".into());
    }
    let mut out = Vec::with_capacity(t.len() / 2);
    let b = t.as_bytes();
    let val = |c: u8| -> Result<u8, String> {
        match c {
            b'0'..=b'9' => Ok(c - b'0'),
            b'a'..=b'f' => Ok(c - b'a' + 10),
            b'A'..=b'F' => Ok(c - b'A' + 10),
            _ => Err(format!("bad hex byte {}", c as char)),
        }
    };
    let mut i = 0;
    while i < b.len() {
        out.push((val(b[i])? << 4) | val(b[i + 1])?);
        i += 2;
    }
    Ok(out)
}

pub enum Rng {
    Os(File),
    Seeded { seed: [u8; 32], ctr: u64 },
}

impl Rng {
    pub fn os() -> Result<Self, String> {
        let f = File::open("/dev/urandom").map_err(|e| format!("open /dev/urandom: {e}"))?;
        Ok(Rng::Os(f))
    }
    pub fn seeded(seed: [u8; 32]) -> Self {
        Rng::Seeded { seed, ctr: 0 }
    }
    pub fn fill(&mut self, buf: &mut [u8]) -> Result<(), String> {
        match self {
            Rng::Os(f) => f.read_exact(buf).map_err(|e| format!("urandom: {e}")),
            Rng::Seeded { seed, ctr } => {
                let mut done = 0usize;
                while done < buf.len() {
                    let mut h = Sha256::new();
                    h.update(b"sealed-rng-v1");
                    h.update(&seed[..]);
                    h.update(&ctr.to_le_bytes());
                    let block = h.finalize();
                    let n = std::cmp::min(32, buf.len() - done);
                    buf[done..done + n].copy_from_slice(&block[..n]);
                    done += n;
                    *ctr = ctr.wrapping_add(1);
                }
                Ok(())
            }
        }
    }
    pub fn label(&mut self) -> Result<Label, String> {
        let mut l = [0u8; LABEL_LEN];
        self.fill(&mut l)?;
        Ok(l)
    }
    pub fn pair(&mut self) -> Result<(Label, Label), String> {
        let l0 = self.label()?;
        let mut l1 = self.label()?;
        // Point-and-permute: the two labels of a pair have opposite colour bits.
        if (l0[0] ^ l1[0]) & 1 == 0 {
            l1[0] ^= 1;
        }
        Ok((l0, l1))
    }
    pub fn scalar(&mut self) -> Result<Scalar, String> {
        let mut b = [0u8; 64];
        self.fill(&mut b)?;
        let s = Scalar::from_bytes_mod_order_wide(&b);
        if s.to_bytes() == [0u8; 32] {
            return Err("zero scalar".into());
        }
        Ok(s)
    }
}

// ---------------------------------------------------------------------------
// minimal JSON parser (netlist + certificates)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn get(&self, k: &str) -> Option<&J> {
        match self {
            J::Obj(v) => v.iter().find(|(n, _)| n == k).map(|(_, x)| x),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            J::Num(n) => Some(*n as i64),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            J::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&[J]> {
        match self {
            J::Arr(a) => Some(a),
            _ => None,
        }
    }
}

struct P<'a> {
    b: &'a [u8],
    i: usize,
}
impl<'a> P<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }
    fn eat(&mut self, c: u8) -> Result<(), String> {
        self.ws();
        if self.i < self.b.len() && self.b[self.i] == c {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("json: expected {} at {}", c as char, self.i))
        }
    }
    fn string(&mut self) -> Result<String, String> {
        self.eat(b'"')?;
        let mut s = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            match c {
                b'"' => return Ok(s),
                b'\\' => {
                    if self.i >= self.b.len() {
                        return Err("json escape eof".into());
                    }
                    let e = self.b[self.i];
                    self.i += 1;
                    match e {
                        b'n' => s.push('\n'),
                        b't' => s.push('\t'),
                        b'r' => s.push('\r'),
                        b'"' => s.push('"'),
                        b'\\' => s.push('\\'),
                        b'/' => s.push('/'),
                        b'u' => {
                            if self.i + 4 > self.b.len() {
                                return Err("json unicode eof".into());
                            }
                            let h = std::str::from_utf8(&self.b[self.i..self.i + 4])
                                .map_err(|_| "json unicode")?;
                            let cp = u32::from_str_radix(h, 16).map_err(|_| "json unicode")?;
                            s.push(char::from_u32(cp).unwrap_or('?'));
                            self.i += 4;
                        }
                        _ => return Err("json escape".into()),
                    }
                }
                _ => s.push(c as char),
            }
        }
        Err("json string eof".into())
    }
    fn value(&mut self) -> Result<J, String> {
        self.ws();
        if self.i >= self.b.len() {
            return Err("json eof".into());
        }
        match self.b[self.i] {
            b'{' => {
                self.i += 1;
                let mut v = Vec::new();
                self.ws();
                if self.i < self.b.len() && self.b[self.i] == b'}' {
                    self.i += 1;
                    return Ok(J::Obj(v));
                }
                loop {
                    let k = self.string()?;
                    self.eat(b':')?;
                    let x = self.value()?;
                    v.push((k, x));
                    self.ws();
                    if self.i < self.b.len() && self.b[self.i] == b',' {
                        self.i += 1;
                    } else {
                        self.eat(b'}')?;
                        break;
                    }
                }
                Ok(J::Obj(v))
            }
            b'[' => {
                self.i += 1;
                let mut a = Vec::new();
                self.ws();
                if self.i < self.b.len() && self.b[self.i] == b']' {
                    self.i += 1;
                    return Ok(J::Arr(a));
                }
                loop {
                    a.push(self.value()?);
                    self.ws();
                    if self.i < self.b.len() && self.b[self.i] == b',' {
                        self.i += 1;
                    } else {
                        self.eat(b']')?;
                        break;
                    }
                }
                Ok(J::Arr(a))
            }
            b'"' => Ok(J::Str(self.string()?)),
            b't' => {
                if self.b[self.i..].starts_with(b"true") {
                    self.i += 4;
                    Ok(J::Bool(true))
                } else {
                    Err("json true".into())
                }
            }
            b'f' => {
                if self.b[self.i..].starts_with(b"false") {
                    self.i += 5;
                    Ok(J::Bool(false))
                } else {
                    Err("json false".into())
                }
            }
            b'n' => {
                if self.b[self.i..].starts_with(b"null") {
                    self.i += 4;
                    Ok(J::Null)
                } else {
                    Err("json null".into())
                }
            }
            _ => {
                let start = self.i;
                while self.i < self.b.len()
                    && (self.b[self.i].is_ascii_digit()
                        || matches!(self.b[self.i], b'-' | b'+' | b'.' | b'e' | b'E'))
                {
                    self.i += 1;
                }
                let t = std::str::from_utf8(&self.b[start..self.i]).map_err(|_| "json num")?;
                let n: f64 = t.parse().map_err(|_| format!("json num '{t}'"))?;
                Ok(J::Num(n))
            }
        }
    }
}

pub fn parse_json(s: &str) -> Result<J, String> {
    let mut p = P { b: s.as_bytes(), i: 0 };
    let v = p.value()?;
    p.ws();
    Ok(v)
}

// ---------------------------------------------------------------------------
// netlist
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct Gate {
    pub op: u8, // b'n', b'c', b't'
    pub a: usize,
    pub b: usize,
    pub t: usize,
}

impl Gate {
    pub fn nrows(&self) -> usize {
        match self.op {
            b'n' => 2,
            b'c' => 4,
            b't' => 8,
            _ => 0,
        }
    }
    // input wires in the order the row index uses (controls, then old/new target)
    pub fn input_wires(&self, _reverse: bool) -> Vec<usize> {
        match self.op {
            b'n' => vec![self.t],
            b'c' => vec![self.a, self.t],
            b't' => vec![self.a, self.b, self.t],
            _ => vec![],
        }
    }
    // output value of the target given the input values (controls..., target)
    pub fn eval(&self, vals: &[u8]) -> u8 {
        match self.op {
            b'n' => vals[0] ^ 1,
            b'c' => vals[1] ^ vals[0],
            b't' => vals[2] ^ (vals[0] & vals[1]),
            _ => 0,
        }
    }
}

pub struct InputDesc {
    pub name: String,
    pub wire: usize,
    pub bits: usize,
}

pub struct OutputDesc {
    pub name: String,
    pub wire: usize,
    pub bits: usize,
}

pub struct Netlist {
    pub gates: Vec<Gate>,
    pub wires: usize,
    pub inputs: Vec<InputDesc>,
    pub outputs: Vec<OutputDesc>,
    pub netlist_sha256: String,
    pub name: String,
}

impl Netlist {
    pub fn private_input_wires(&self) -> Vec<usize> {
        // st.b0 .. st.bN-1: LSBit of each 64-bit input field is the private
        // bit. Parse the full numeric index (not just one digit) and return
        // wires in bit-index order.
        let mut v: Vec<(usize, usize)> = Vec::new();
        for inp in &self.inputs {
            if let Some(rest) = inp.name.strip_prefix("st.b") {
                if !rest.is_empty() && rest.bytes().all(|c| c.is_ascii_digit()) {
                    if let Ok(idx) = rest.parse::<usize>() {
                        v.push((idx, inp.wire));
                    }
                }
            }
        }
        v.sort_by_key(|(idx, _)| *idx);
        if let Some((last, _)) = v.last() {
            if *last + 1 != v.len() {
                // Non-contiguous private bit names are rejected by the
                // protocol layer; keep the parsed order for diagnostics.
                return v.into_iter().map(|(_, w)| w).collect();
            }
        }
        v.into_iter().map(|(_, w)| w).collect()
    }
    pub fn score_output(&self) -> Result<(&str, usize, usize), String> {
        for o in &self.outputs {
            if o.name == "ret.s" {
                if o.bits != 64 {
                    return Err(format!("ret.s bits = {}, want 64", o.bits));
                }
                return Ok((o.name.as_str(), o.wire, o.bits));
            }
        }
        Err("netlist has no ret.s output".into())
    }
    pub fn nrows_total(&self) -> usize {
        self.gates.iter().map(|g| g.nrows() * 2).sum()
    }
    pub fn gate_offsets(&self) -> Vec<usize> {
        // byte offset of each gate's block: [forward nrows rows][backward nrows rows]
        let mut offs = Vec::with_capacity(self.gates.len());
        let mut cur = 0usize;
        for g in &self.gates {
            offs.push(cur);
            cur += g.nrows() * 2 * LABEL_LEN;
        }
        offs
    }
}

fn arr_field<'a>(root: &'a J, fn0: &'a J, key: &str) -> Result<&'a [J], String> {
    let v = fn0
        .get(key)
        .or_else(|| root.get(key))
        .ok_or_else(|| format!("netlist missing {key}"))?
        .as_arr()
        .ok_or_else(|| format!("netlist {key} not array"))?;
    Ok(v)
}

pub fn load_netlist(path: &std::path::Path) -> Result<Netlist, String> {
    let txt = std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let root = parse_json(&txt)?;
    let fns = root
        .get("functions")
        .and_then(|x| x.as_arr())
        .ok_or("netlist: no functions")?;
    let f0 = fns.first().ok_or("netlist: empty functions")?;
    let garr = f0.get("gates_ir").and_then(|x| x.as_arr()).ok_or("netlist: no gates_ir")?;
    let mut gates = Vec::with_capacity(garr.len());
    for (gi, row) in garr.iter().enumerate() {
        let a = row.as_arr().ok_or_else(|| format!("gate {gi} not array"))?;
        let op = a
            .first()
            .and_then(|x| x.as_str())
            .ok_or_else(|| format!("gate {gi} no op"))?
            .as_bytes();
        let op = *op.first().ok_or("empty op")?;
        let num = |k: usize| -> Result<usize, String> {
            a.get(k)
                .and_then(|x| x.as_i64())
                .map(|n| n as usize)
                .ok_or_else(|| format!("gate {gi} field {k}"))
        };
        let g = match op {
            b'n' => Gate { op, a: 0, b: 0, t: num(1)? },
            b'c' => Gate { op, a: num(1)?, b: 0, t: num(2)? },
            b't' => Gate { op, a: num(1)?, b: num(2)?, t: num(3)? },
            other => return Err(format!("gate {gi} unknown op {}", other as char)),
        };
        gates.push(g);
    }
    let wires = f0
        .get("wires")
        .and_then(|x| x.as_i64())
        .ok_or("netlist: no wires")? as usize;
    let iarr = arr_field(&root, f0, "inputs")?;
    let mut inputs = Vec::new();
    for it in iarr {
        let name = it.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let wire = it.get("wire").and_then(|x| x.as_i64()).unwrap_or(-1);
        let bits = it.get("bits").and_then(|x| x.as_i64()).unwrap_or(0);
        if wire < 0 {
            return Err("netlist input missing wire".into());
        }
        inputs.push(InputDesc { name, wire: wire as usize, bits: bits as usize });
    }
    let oarr = arr_field(&root, f0, "outputs")?;
    let mut outputs = Vec::new();
    for it in oarr {
        let name = it.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let wire = it.get("wire").and_then(|x| x.as_i64()).unwrap_or(-1);
        let bits = it.get("bits").and_then(|x| x.as_i64()).unwrap_or(0);
        if wire < 0 {
            return Err("netlist output missing wire".into());
        }
        outputs.push(OutputDesc { name, wire: wire as usize, bits: bits as usize });
    }
    let netlist_sha256 = f0
        .get("netlist_sha256")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let name = f0.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
    if netlist_sha256.is_empty() {
        return Err("netlist missing netlist_sha256".into());
    }
    // sanity: wires within range
    for g in &gates {
        let mut ids = g.input_wires(false);
        ids.push(g.t);
        for w in ids {
            if w >= wires {
                return Err(format!("gate references wire {w} >= {wires}"));
            }
        }
    }
    Ok(Netlist { gates, wires, inputs, outputs, netlist_sha256, name })
}

// ---------------------------------------------------------------------------
// garbled circuit tables
// ---------------------------------------------------------------------------

pub fn prf(gid: usize, dir: u8, labels: &[Label]) -> Label {
    let mut h = Sha256::new();
    h.update(b"cyenc-gate-v1");
    h.update(&(gid as u32).to_le_bytes());
    h.update(&[dir]);
    for l in labels {
        h.update(l);
    }
    let d = h.finalize();
    let mut out = [0u8; LABEL_LEN];
    out.copy_from_slice(&d[..LABEL_LEN]);
    out
}

fn xor_label(a: &Label, b: &Label) -> Label {
    let mut o = [0u8; LABEL_LEN];
    for i in 0..LABEL_LEN {
        o[i] = a[i] ^ b[i];
    }
    o
}

pub fn color(l: &Label) -> u8 {
    l[0] & 1
}

// row index from colour bits in input order
fn row_index(labels: &[Label]) -> usize {
    let mut idx = 0usize;
    for (i, l) in labels.iter().enumerate() {
        idx |= (color(l) as usize) << i;
    }
    idx
}

pub struct Garbled {
    pub initial_pairs: Vec<(Label, Label)>,
    pub table_blob: Vec<u8>,
    pub decode_pairs: Vec<(Label, Label)>,
    pub private_wires: Vec<usize>,
    pub out_wire: usize,
    pub out_bits: usize,
    pub table_sha256: [u8; 32],
    pub all_labels: Vec<Label>,
}

pub fn garble(net: &Netlist, rng: &mut Rng) -> Result<Garbled, String> {
    let n = net.wires;
    let mut cur: Vec<(Label, Label)> = Vec::with_capacity(n);
    let mut all_labels: Vec<Label> = Vec::with_capacity((n + net.gates.len()) * 2);
    for _ in 0..n {
        let p = rng.pair()?;
        all_labels.push(p.0);
        all_labels.push(p.1);
        cur.push(p);
    }
    let initial_pairs = cur.clone();
    let gate_offsets = net.gate_offsets();
    let mut blob = vec![0u8; gate_offsets.last().copied().unwrap_or(0) + {
        net.gates.last().map(|g| g.nrows() * 2 * LABEL_LEN).unwrap_or(0)
    }];
    for (gi, g) in net.gates.iter().enumerate() {
        let nrows = g.nrows();
        let ids = g.input_wires(false);
        let old_pairs: Vec<(Label, Label)> = ids.iter().map(|&w| cur[w]).collect();
        let new_pair = rng.pair()?;
        all_labels.push(new_pair.0);
        all_labels.push(new_pair.1);
        let base = gate_offsets[gi];
        // forward rows: inputs are controls + old target
        for combo in 0..nrows {
            let lab: Vec<Label> = (0..ids.len())
                .map(|k| {
                    let bit = (combo >> k) & 1;
                    if bit == 0 {
                        old_pairs[k].0
                    } else {
                        old_pairs[k].1
                    }
                })
                .collect();
            let vals: Vec<u8> = (0..ids.len()).map(|k| ((combo >> k) & 1) as u8).collect();
            let out_bit = g.eval(&vals) as usize;
            let out_lab = if out_bit == 0 { new_pair.0 } else { new_pair.1 };
            let pad = prf(gi, 0, &lab);
            let row = xor_label(&out_lab, &pad);
            let ridx = row_index(&lab);
            let off = base + ridx * LABEL_LEN;
            blob[off..off + LABEL_LEN].copy_from_slice(&row);
        }
        // backward rows: inputs are controls + new target; output is old target
        let bbase = base + nrows * LABEL_LEN;
        for combo in 0..nrows {
            let k_count = ids.len();
            let mut lab: Vec<Label> = Vec::with_capacity(k_count);
            let mut vals: Vec<u8> = Vec::with_capacity(k_count);
            for k in 0..k_count {
                let bit = ((combo >> k) & 1) as u8;
                vals.push(bit);
                let pair = if k + 1 == k_count {
                    new_pair
                } else {
                    old_pairs[k]
                };
                lab.push(if bit == 0 { pair.0 } else { pair.1 });
            }
            let old_bit = g.eval(&vals) as usize;
            let old_lab = if old_bit == 0 { old_pairs[k_count - 1].0 } else { old_pairs[k_count - 1].1 };
            let pad = prf(gi, 1, &lab);
            let row = xor_label(&old_lab, &pad);
            let ridx = row_index(&lab);
            let off = bbase + ridx * LABEL_LEN;
            blob[off..off + LABEL_LEN].copy_from_slice(&row);
        }
        cur[g.t] = new_pair;
    }
    let (_, out_wire, out_bits) = net.score_output()?;
    let mut decode_pairs = Vec::with_capacity(out_bits);
    for i in 0..out_bits {
        let w = out_wire + i;
        if w >= n {
            return Err(format!("output wire {w} out of range"));
        }
        decode_pairs.push(cur[w]);
    }
    let private_wires = net.private_input_wires();
    let table_sha256 = sha256(&blob);
    Ok(Garbled {
        initial_pairs,
        table_blob: blob,
        decode_pairs,
        private_wires,
        out_wire,
        out_bits,
        table_sha256,
        all_labels,
    })
}

pub struct TablesMsg {
    pub wires: usize,
    pub out_wire: usize,
    pub out_bits: usize,
    pub init_labels: Vec<Label>, // L0 for every wire except private wires (zeros there)
    pub decode: Vec<(Label, Label)>,
    pub table_blob: Vec<u8>,
    pub private_wires: Vec<usize>,
}

impl TablesMsg {
    pub fn encode(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(24 + self.init_labels.len() * 16 + self.decode.len() * 32 + self.table_blob.len());
        v.extend_from_slice(&(self.wires as u32).to_le_bytes());
        v.extend_from_slice(&(self.out_wire as u32).to_le_bytes());
        v.extend_from_slice(&(self.out_bits as u32).to_le_bytes());
        v.extend_from_slice(&(self.private_wires.len() as u32).to_le_bytes());
        v.extend_from_slice(&(self.table_blob.len() as u64).to_le_bytes());
        for w in &self.private_wires {
            v.extend_from_slice(&(*w as u32).to_le_bytes());
        }
        for l in &self.init_labels {
            v.extend_from_slice(l);
        }
        for (a, b) in &self.decode {
            v.extend_from_slice(a);
            v.extend_from_slice(b);
        }
        v.extend_from_slice(&self.table_blob);
        v
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let mut p = 0usize;
        let u32_at = |p: usize| -> Result<usize, String> {
            if p + 4 > bytes.len() {
                return Err("tables truncated".into());
            }
            Ok(u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()) as usize)
        };
        let wires = u32_at(0)?;
        let out_wire = u32_at(4)?;
        let out_bits = u32_at(8)?;
        let np = u32_at(12)?;
        if p + 20 > bytes.len() {
            return Err("tables truncated".into());
        }
        let tlen = u64::from_le_bytes(bytes[16..24].try_into().unwrap()) as usize;
        p = 24;
        if p + np * 4 > bytes.len() {
            return Err("tables private wires truncated".into());
        }
        let mut private_wires = Vec::with_capacity(np);
        for i in 0..np {
            private_wires.push(u32_at(p + i * 4)?);
        }
        p += np * 4;
        let need_init = wires * LABEL_LEN;
        if p + need_init + out_bits * 32 + tlen != bytes.len() {
            return Err(format!(
                "tables length mismatch: have {}, need {}",
                bytes.len(),
                p + need_init + out_bits * 32 + tlen
            ));
        }
        let mut init_labels = Vec::with_capacity(wires);
        for _ in 0..wires {
            let mut l = [0u8; LABEL_LEN];
            l.copy_from_slice(&bytes[p..p + LABEL_LEN]);
            p += LABEL_LEN;
            init_labels.push(l);
        }
        let mut decode = Vec::with_capacity(out_bits);
        for _ in 0..out_bits {
            let mut a = [0u8; LABEL_LEN];
            let mut b = [0u8; LABEL_LEN];
            a.copy_from_slice(&bytes[p..p + LABEL_LEN]);
            b.copy_from_slice(&bytes[p + LABEL_LEN..p + 32]);
            p += 32;
            decode.push((a, b));
        }
        let table_blob = bytes[p..p + tlen].to_vec();
        Ok(TablesMsg { wires, out_wire, out_bits, init_labels, decode, table_blob, private_wires })
    }
}

// Evaluate gate list in the forward direction. `cur` carries the label of every wire.
pub fn eval_forward(net: &Netlist, cur: &mut Vec<Label>, blob: &[u8]) -> Result<(), String> {
    let mut off = 0usize;
    for (gi, g) in net.gates.iter().enumerate() {
        let nrows = g.nrows();
        let ids = g.input_wires(false);
        let labs: Vec<Label> = ids.iter().map(|&w| cur[w]).collect();
        let ridx = row_index(&labs);
        let roff = off + ridx * LABEL_LEN;
        if roff + LABEL_LEN > blob.len() {
            return Err("table blob too short (forward)".into());
        }
        let row = &blob[roff..roff + LABEL_LEN];
        let pad = prf(gi, 0, &labs);
        let mut out = [0u8; LABEL_LEN];
        for i in 0..LABEL_LEN {
            out[i] = row[i] ^ pad[i];
        }
        cur[g.t] = out;
        off += nrows * 2 * LABEL_LEN;
    }
    Ok(())
}

// Evaluate the backward tables. Starts from final labels and restores the initial labels.
pub fn eval_backward(net: &Netlist, cur: &mut Vec<Label>, blob: &[u8]) -> Result<(), String> {
    let offs = net.gate_offsets();
    for (gi, g) in net.gates.iter().enumerate().rev() {
        let nrows = g.nrows();
        let ids = g.input_wires(false);
        // controls + new target label (the current label of the target wire)
        let k = ids.len();
        let mut labs: Vec<Label> = Vec::with_capacity(k);
        for j in 0..k - 1 {
            labs.push(cur[ids[j]]);
        }
        labs.push(cur[g.t]);
        let ridx = row_index(&labs);
        let roff = offs[gi] + (nrows + ridx) * LABEL_LEN;
        if roff + LABEL_LEN > blob.len() {
            return Err("table blob too short (backward)".into());
        }
        let row = &blob[roff..roff + LABEL_LEN];
        let pad = prf(gi, 1, &labs);
        let mut old = [0u8; LABEL_LEN];
        for i in 0..LABEL_LEN {
            old[i] = row[i] ^ pad[i];
        }
        cur[g.t] = old;
    }
    Ok(())
}

// Build the completed tables message from a garbled circuit.
pub fn tables_message(net: &Netlist, g: &Garbled) -> TablesMsg {
    let mut init_labels = vec![[0u8; LABEL_LEN]; net.wires];
    let privset: HashSet<usize> = g.private_wires.iter().copied().collect();
    for w in 0..net.wires {
        if !privset.contains(&w) {
            init_labels[w] = g.initial_pairs[w].0; // public initial value is 0
        }
    }
    TablesMsg {
        wires: net.wires,
        out_wire: g.out_wire,
        out_bits: g.out_bits,
        init_labels,
        decode: g.decode_pairs.clone(),
        table_blob: g.table_blob.clone(),
        private_wires: g.private_wires.clone(),
    }
}

pub struct EvalResult {
    pub score: i64,
    pub output_labels: Vec<Label>,
    pub start_labels: Vec<Label>,
    pub recovered_labels: Vec<Label>,
    pub inverse_labels: bool,
}

pub fn evaluate(
    net: &Netlist,
    tables: &TablesMsg,
    private_labels: &[Label],
) -> Result<EvalResult, String> {
    if tables.wires != net.wires {
        return Err("tables wires mismatch".into());
    }
    if tables.private_wires != net.private_input_wires() {
        return Err("tables private wire list mismatch".into());
    }
    if tables.private_wires.len() != private_labels.len() {
        return Err(format!(
            "need {} private labels, got {}",
            tables.private_wires.len(),
            private_labels.len()
        ));
    }
    let expect_bytes = net.nrows_total() * LABEL_LEN;
    if tables.table_blob.len() != expect_bytes {
        return Err(format!(
            "table blob length {} != expected {}",
            tables.table_blob.len(),
            expect_bytes
        ));
    }
    let mut cur = tables.init_labels.clone();
    for (i, l) in private_labels.iter().enumerate() {
        cur[tables.private_wires[i]] = *l;
    }
    let start = cur.clone();
    let _ = net.gate_offsets();
    eval_forward(net, &mut cur, &tables.table_blob)?;
    let mut out_labels = Vec::with_capacity(tables.out_bits);
    let mut score = 0i64;
    for i in 0..tables.out_bits {
        let w = tables.out_wire + i;
        let l = cur[w];
        let (p0, p1) = tables.decode[i];
        if l == p0 {
            // bit 0
        } else if l == p1 {
            score |= 1i64 << i;
        } else {
            return Err(format!("decode failed at output wire {w}"));
        }
        out_labels.push(l);
    }
    // backward pass
    let mut back = cur.clone();
    eval_backward(net, &mut back, &tables.table_blob)?;
    let inverse_labels = back == start;
    if !inverse_labels {
        return Err("backward pass did not restore the initial labels".into());
    }
    Ok(EvalResult {
        score,
        output_labels: out_labels,
        start_labels: start,
        recovered_labels: back,
        inverse_labels,
    })
}

// ---------------------------------------------------------------------------
// oblivious transfer: Chou-Orlandi "simplest OT" over Ristretto255
// ---------------------------------------------------------------------------

fn compress(p: &RistrettoPoint) -> [u8; 32] {
    p.compress().to_bytes()
}

fn decompress(b: &[u8; 32]) -> Result<RistrettoPoint, String> {
    CompressedRistretto(*b)
        .decompress()
        .ok_or_else(|| "invalid Ristretto point".to_string())
}

fn ot_pad(point: &[u8; 32], i: u8) -> Label {
    let mut h = Sha256::new();
    h.update(b"sealed-ot-pad-v1");
    h.update(point);
    h.update(&[i]);
    let d = h.finalize();
    let mut out = [0u8; LABEL_LEN];
    out.copy_from_slice(&d[..LABEL_LEN]);
    out
}

pub struct OtRequest {
    pub a: Scalar,
    pub a_pub: [u8; 32],
}

pub fn ot_receiver_prepare(rng: &mut Rng, bit: u8) -> Result<OtRequest, String> {
    let a = rng.scalar()?;
    let mut p = a * RISTRETTO_BASEPOINT_POINT;
    if bit == 1 {
        p -= RISTRETTO_BASEPOINT_POINT;
    }
    Ok(OtRequest { a, a_pub: compress(&p) })
}

pub fn ot_receiver_extract(req: &OtRequest, bit: u8, reply: &[u8; 64]) -> Result<Label, String> {
    let mut bb = [0u8; 32];
    bb.copy_from_slice(&reply[..32]);
    let b_point = decompress(&bb)?;
    let p = (req.a * b_point).compress().to_bytes();
    let pad = ot_pad(&p, bit);
    let ct = if bit == 0 { &reply[32..48] } else { &reply[48..64] };
    let mut out = [0u8; LABEL_LEN];
    for i in 0..LABEL_LEN {
        out[i] = ct[i] ^ pad[i];
    }
    Ok(out)
}

pub fn ot_sender_reply(
    rng: &mut Rng,
    a_pub: &[u8; 32],
    m0: &Label,
    m1: &Label,
) -> Result<[u8; 64], String> {
    let a_point = decompress(a_pub)?;
    let b = rng.scalar()?;
    let b_point = b * RISTRETTO_BASEPOINT_POINT;
    let p0 = (b * a_point).compress().to_bytes();
    let p1 = (b * (a_point + RISTRETTO_BASEPOINT_POINT)).compress().to_bytes();
    let pad0 = ot_pad(&p0, 0);
    let pad1 = ot_pad(&p1, 1);
    let mut out = [0u8; 64];
    out[..32].copy_from_slice(&compress(&b_point));
    for i in 0..LABEL_LEN {
        out[32 + i] = m0[i] ^ pad0[i];
        out[48 + i] = m1[i] ^ pad1[i];
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// message framing + transcript
// ---------------------------------------------------------------------------

pub const MSG_HELLO: u8 = 1;
pub const MSG_OT_REQ: u8 = 2;
pub const MSG_OT_REP: u8 = 3;
pub const MSG_TABLES: u8 = 4;
pub const MSG_ACK: u8 = 5;
pub const MSG_CERT: u8 = 6;

pub fn label_for_tag(tag: u8) -> &'static str {
    match tag {
        MSG_HELLO => "hello",
        MSG_OT_REQ => "ot_req",
        MSG_OT_REP => "ot_rep",
        MSG_TABLES => "tables",
        MSG_ACK => "ack",
        MSG_CERT => "cert",
        _ => "unknown",
    }
}

// Protocol v2 frame: [magic "SI"][version u8][tag u8][len u32 big-endian][payload].
// Version, magic, tag and a hard length cap are checked before allocation.
pub fn send_msg(s: &mut impl Write, tag: u8, payload: &[u8]) -> Result<(), String> {
    if tag == 0 || tag > MSG_CERT {
        return Err(format!("bad message tag {tag}"));
    }
    if payload.len() > MAX_MSG_BYTES {
        return Err(format!("payload too large: {}", payload.len()));
    }
    let mut hdr = [0u8; 8];
    hdr[0..2].copy_from_slice(&FRAME_MAGIC);
    hdr[2] = PROTOCOL_VERSION;
    hdr[3] = tag;
    hdr[4..8].copy_from_slice(&(payload.len() as u32).to_be_bytes());
    s.write_all(&hdr).map_err(|e| format!("write header: {e}"))?;
    s.write_all(payload).map_err(|e| format!("write payload: {e}"))?;
    s.flush().map_err(|e| format!("flush: {e}"))
}

pub fn recv_msg(s: &mut impl Read) -> Result<(u8, Vec<u8>), String> {
    let mut h = [0u8; 8];
    s.read_exact(&mut h).map_err(|e| format!("read header: {e}"))?;
    if h[0..2] != FRAME_MAGIC {
        return Err(format!("bad frame magic {:02x}{:02x}", h[0], h[1]));
    }
    if h[2] != PROTOCOL_VERSION {
        return Err(format!(
            "protocol version mismatch: got {} want {}",
            h[2], PROTOCOL_VERSION
        ));
    }
    let tag = h[3];
    if tag == 0 || tag > MSG_CERT {
        return Err(format!("bad message tag {tag}"));
    }
    let len = u32::from_be_bytes(h[4..8].try_into().unwrap()) as usize;
    if len > MAX_MSG_BYTES {
        return Err(format!("message too large: {len}"));
    }
    let mut p = vec![0u8; len];
    s.read_exact(&mut p).map_err(|e| format!("read payload: {e}"))?;
    Ok((tag, p))
}

// ---------------------------------------------------------------------------
// certificate signing (server) and offline verification (client)
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct CertFields {
    pub model_sha256: String,
    pub netlist_sha256: String,
    pub table_sha256: String,
    pub ot_rounds: usize,
    pub server_nonce: String,
    pub client_nonce: String,
    pub ack_digest: String,
    pub transcript_sha256: String,
}

impl CertFields {
    pub fn body(&self) -> String {
        format!(
            "sealed-inference-v2|model={}|netlist={}|tables={}|ot={}|server_nonce={}|client_nonce={}|ack={}|transcript={}",
            self.model_sha256,
            self.netlist_sha256,
            self.table_sha256,
            self.ot_rounds,
            self.server_nonce,
            self.client_nonce,
            self.ack_digest,
            self.transcript_sha256
        )
    }
}

pub fn keygen(rng: &mut Rng) -> Result<(SigningKey, VerifyingKey), String> {
    let mut seed = [0u8; 32];
    rng.fill(&mut seed)?;
    let sk = SigningKey::from_bytes(&seed);
    let vk = sk.verifying_key();
    Ok((sk, vk))
}

pub fn sign_cert(sk: &SigningKey, fields: &CertFields) -> String {
    let body = fields.body();
    let sig = sk.sign(body.as_bytes());
    format!(
        "{{\"body\":\"{}\",\"signature\":\"{}\",\"pubkey\":\"{}\"}}",
        body,
        hex(&sig.to_bytes()),
        hex(&sk.verifying_key().to_bytes())
    )
}

pub struct ParsedCert {
    pub body: String,
    pub signature: Vec<u8>,
    pub pubkey: Vec<u8>,
}

pub fn parse_cert(txt: &str) -> Result<ParsedCert, String> {
    let j = parse_json(txt)?;
    let body = j.get("body").and_then(|x| x.as_str()).ok_or("cert: no body")?.to_string();
    let signature = unhex(j.get("signature").and_then(|x| x.as_str()).ok_or("cert: no signature")?)?;
    let pubkey = unhex(j.get("pubkey").and_then(|x| x.as_str()).ok_or("cert: no pubkey")?)?;
    Ok(ParsedCert { body, signature, pubkey })
}

pub fn verify_cert(
    cert_txt: &str,
    expected_pubkey: &[u8],
    expected: &CertFields,
) -> Result<(), String> {
    let c = parse_cert(cert_txt)?;
    if c.pubkey != expected_pubkey {
        return Err("cert: pubkey does not match the trust anchor".into());
    }
    let want_body = expected.body();
    if c.body != want_body {
        return Err("cert: body does not match this session (replay or mismatch)".into());
    }
    let pk: [u8; 32] = c
        .pubkey
        .as_slice()
        .try_into()
        .map_err(|_| "cert: bad pubkey length")?;
    let vk = VerifyingKey::from_bytes(&pk).map_err(|e| format!("cert: bad pubkey: {e}"))?;
    let sig: [u8; 64] = c
        .signature
        .as_slice()
        .try_into()
        .map_err(|_| "cert: bad sig length")?;
    let sig = Signature::from_bytes(&sig);
    vk.verify_strict(c.body.as_bytes(), &sig)
        .map_err(|e| format!("cert: signature check failed: {e}"))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// model reference (plaintext, for audit in selftest and harness)
// ---------------------------------------------------------------------------

pub struct HiddenUnit {
    pub thr: i64,
    pub out: i64,
    pub terms: Vec<(usize, i64)>,
}

pub struct ModelParams {
    pub bits: usize,
    pub threshold: i64,
    pub bias: i64,
    pub hidden: Vec<HiddenUnit>,
    pub residual: Vec<(usize, i64)>,
}

const MODEL_PARAMS_TXT: &str = include_str!("../../../src/model_params.txt");

fn parse_terms(parts: &[&str]) -> Result<Vec<(usize, i64)>, String> {
    let mut v = Vec::new();
    for p in parts {
        let (a, b) = p
            .split_once(':')
            .ok_or_else(|| format!("bad term '{p}' (want idx:weight)"))?;
        let idx: usize = a.parse().map_err(|_| format!("bad term index '{a}'"))?;
        let w: i64 = b.parse().map_err(|_| format!("bad term weight '{b}'"))?;
        if w == 0 {
            continue;
        }
        if w < 0 {
            return Err(format!("negative term weight in '{p}'"));
        }
        v.push((idx, w));
    }
    Ok(v)
}

pub fn parse_model_params(txt: &str) -> Result<ModelParams, String> {
    let mut bits: Option<usize> = None;
    let mut threshold: Option<i64> = None;
    let mut bias: Option<i64> = None;
    let mut hidden_by_idx: Vec<(usize, HiddenUnit)> = Vec::new();
    let mut residual: Vec<(usize, i64)> = Vec::new();
    for (lineno, raw) in txt.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let p: Vec<&str> = line.split_whitespace().collect();
        match p[0] {
            "bits" => {
                if p.len() != 2 {
                    return Err(format!("model params line {}: bad bits line", lineno + 1));
                }
                bits = Some(
                    p[1].parse()
                        .map_err(|_| format!("model params line {}: bad bits", lineno + 1))?,
                );
            }
            "threshold" => {
                if p.len() != 2 {
                    return Err(format!(
                        "model params line {}: bad threshold line",
                        lineno + 1
                    ));
                }
                threshold = Some(
                    p[1].parse()
                        .map_err(|_| format!("model params line {}: bad threshold", lineno + 1))?,
                );
            }
            "bias" => {
                if p.len() != 2 {
                    return Err(format!("model params line {}: bad bias line", lineno + 1));
                }
                bias = Some(
                    p[1].parse()
                        .map_err(|_| format!("model params line {}: bad bias", lineno + 1))?,
                );
            }
            "hidden" => {
                if p.len() < 8 || p[2] != "threshold" || p[4] != "out" || p[6] != "terms" {
                    return Err(format!(
                        "model params line {}: bad hidden line",
                        lineno + 1
                    ));
                }
                let idx: usize = p[1]
                    .parse()
                    .map_err(|_| format!("model params line {}: bad hidden idx", lineno + 1))?;
                let thr: i64 = p[3]
                    .parse()
                    .map_err(|_| format!("model params line {}: bad hidden threshold", lineno + 1))?;
                let out: i64 = p[5]
                    .parse()
                    .map_err(|_| format!("model params line {}: bad hidden out", lineno + 1))?;
                if out <= 0 {
                    return Err(format!(
                        "model params line {}: hidden out must be positive",
                        lineno + 1
                    ));
                }
                let terms = parse_terms(&p[7..])
                    .map_err(|e| format!("model params line {}: {e}", lineno + 1))?;
                hidden_by_idx.push((idx, HiddenUnit { thr, out, terms }));
            }
            "residual" => {
                if p.len() > 1 {
                    residual.extend(
                        parse_terms(&p[1..])
                            .map_err(|e| format!("model params line {}: {e}", lineno + 1))?,
                    );
                }
            }
            other => {
                return Err(format!(
                    "model params line {}: unknown key '{other}'",
                    lineno + 1
                ))
            }
        }
    }
    let bits = bits.ok_or("model params: missing bits")?;
    let threshold = threshold.ok_or("model params: missing threshold")?;
    let bias = bias.ok_or("model params: missing bias")?;
    if bits == 0 || bits > 60 {
        return Err("model params: bits must be in 1..60".into());
    }
    hidden_by_idx.sort_by_key(|(i, _)| *i);
    for (want, (got, _)) in hidden_by_idx.iter().enumerate() {
        if want != *got {
            return Err("model params: hidden indices must be contiguous from 0".into());
        }
    }
    let hidden: Vec<HiddenUnit> = hidden_by_idx.into_iter().map(|(_, h)| h).collect();
    if hidden.is_empty() {
        return Err("model params: at least one hidden unit required".into());
    }
    for h in &hidden {
        if h.terms.is_empty() {
            return Err("model params: hidden unit with no terms".into());
        }
        for (i, _) in &h.terms {
            if *i >= bits {
                return Err(format!("model params: hidden term index {i} >= bits {bits}"));
            }
        }
    }
    for (i, _) in &residual {
        if *i >= bits {
            return Err(format!("model params: residual term index {i} >= bits {bits}"));
        }
    }
    Ok(ModelParams { bits, threshold, bias, hidden, residual })
}

pub fn model_params() -> &'static ModelParams {
    static PARAMS: OnceLock<ModelParams> = OnceLock::new();
    PARAMS.get_or_init(|| {
        parse_model_params(MODEL_PARAMS_TXT)
            .unwrap_or_else(|e| panic!("embedded model_params.txt invalid: {e}"))
    })
}

pub fn threshold() -> i64 {
    model_params().threshold
}

pub fn score_reference(input: u32) -> i64 {
    let p = model_params();
    let x = input as u64;
    let mut score = p.bias;
    for h in &p.hidden {
        let mut hsum = 0i64;
        for (i, w) in &h.terms {
            if (x >> i) & 1 == 1 {
                hsum += w;
            }
        }
        if hsum >= h.thr {
            score += h.out;
        }
    }
    for (i, w) in &p.residual {
        if (x >> i) & 1 == 1 {
            score += w;
        }
    }
    score
}

pub fn input_bits(input: u32) -> Vec<u8> {
    (0..model_params().bits)
        .map(|i| ((input >> i) & 1) as u8)
        .collect()
}

pub fn input_max() -> u32 {
    let bits = model_params().bits;
    if bits >= 32 {
        u32::MAX
    } else {
        (1u32 << bits) - 1
    }
}

// ---------------------------------------------------------------------------
// protocol payload helpers
// ---------------------------------------------------------------------------

pub struct Hello {
    pub version: u8,
    pub server_nonce: [u8; 16],
    pub model_sha256: [u8; 32],
    pub netlist_sha256: [u8; 32],
    pub pubkey: [u8; 32],
}

impl Hello {
    pub fn encode(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(1 + 16 + 32 + 32 + 32);
        v.push(self.version);
        v.extend_from_slice(&self.server_nonce);
        v.extend_from_slice(&self.model_sha256);
        v.extend_from_slice(&self.netlist_sha256);
        v.extend_from_slice(&self.pubkey);
        v
    }
    pub fn decode(b: &[u8]) -> Result<Self, String> {
        if b.len() != 1 + 16 + 32 + 32 + 32 {
            return Err(format!("hello length {}", b.len()));
        }
        let mut server_nonce = [0u8; 16];
        let mut model_sha256 = [0u8; 32];
        let mut netlist_sha256 = [0u8; 32];
        let mut pubkey = [0u8; 32];
        server_nonce.copy_from_slice(&b[1..17]);
        model_sha256.copy_from_slice(&b[17..49]);
        netlist_sha256.copy_from_slice(&b[49..81]);
        pubkey.copy_from_slice(&b[81..113]);
        Ok(Hello { version: b[0], server_nonce, model_sha256, netlist_sha256, pubkey })
    }
}

pub fn ot_req_encode(client_nonce: &[u8; 16], reqs: &[OtRequest]) -> Vec<u8> {
    let mut v = Vec::with_capacity(16 + reqs.len() * 32);
    v.extend_from_slice(client_nonce);
    for r in reqs {
        v.extend_from_slice(&r.a_pub);
    }
    v
}

pub fn ot_req_decode(b: &[u8]) -> Result<([u8; 16], Vec<[u8; 32]>), String> {
    if b.len() < 16 || (b.len() - 16) % 32 != 0 {
        return Err("ot_req length".into());
    }
    let mut n = [0u8; 16];
    n.copy_from_slice(&b[..16]);
    let mut pts = Vec::new();
    let mut p = 16;
    while p < b.len() {
        let mut a = [0u8; 32];
        a.copy_from_slice(&b[p..p + 32]);
        pts.push(a);
        p += 32;
    }
    Ok((n, pts))
}

pub fn ack_digest(
    client_nonce: &[u8],
    server_nonce: &[u8],
    table_sha: &[u8],
    out_label_hash: &[u8],
) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"sealed-ack-v1");
    h.update(client_nonce);
    h.update(server_nonce);
    h.update(table_sha);
    h.update(out_label_hash);
    let d = h.finalize();
    let mut o = [0u8; 32];
    o.copy_from_slice(&d);
    o
}

pub fn labels_hash(labels: &[Vec<u8>]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"sealed-labels-v1");
    for l in labels {
        h.update(&(l.len() as u32).to_le_bytes());
        h.update(l);
    }
    let d = h.finalize();
    let mut o = [0u8; 32];
    o.copy_from_slice(&d);
    o
}

pub fn output_label_vec(labels: &[Label]) -> Vec<Vec<u8>> {
    labels.iter().map(|l| l.to_vec()).collect()
}

pub fn transcript_hash(entries: &[(u8, Vec<u8>)]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"sealed-transcript-v1");
    for (tag, payload) in entries {
        h.update(&[*tag]);
        h.update(&(payload.len() as u32).to_le_bytes());
        h.update(payload);
    }
    let d = h.finalize();
    let mut o = [0u8; 32];
    o.copy_from_slice(&d);
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn hex_roundtrip_and_reject() {
        let b = [0u8, 1, 0xab, 0xff];
        assert_eq!(hex(&b), "0001abff");
        assert_eq!(unhex("0001ABff").unwrap(), b);
        assert!(unhex("0").is_err());
        assert!(unhex("zz").is_err());
    }

    #[test]
    fn params_parse_and_reference() {
        let p = model_params();
        assert_eq!(p.bits, 24);
        assert_eq!(p.hidden.len(), 8);
        assert_eq!(p.threshold, 32);
        assert_eq!(input_bits(0x123456).len(), 24);
        assert_eq!(score_reference(0x123456), 7);
        // score range stays inside the public threshold comparison window
        assert!(score_reference(0) <= p.threshold);
        assert!(score_reference(0xffffff) >= p.threshold);
        assert!(parse_model_params("bits 2\nbias 1\nthreshold 1\n").is_err());
        assert!(parse_model_params("bits 2\nbias 1\nthreshold 1\nhidden 0 threshold 1 out 1 terms 3:1\n").is_err());
    }

    #[test]
    fn deterministic_rng() {
        let mut a = Rng::seeded([9u8; 32]);
        let mut b = Rng::seeded([9u8; 32]);
        let mut c = Rng::seeded([10u8; 32]);
        let mut x = [0u8; 48];
        let mut y = [0u8; 48];
        let mut z = [0u8; 48];
        a.fill(&mut x).unwrap();
        b.fill(&mut y).unwrap();
        c.fill(&mut z).unwrap();
        assert_eq!(x, y);
        assert_ne!(x, z);
    }

    #[test]
    fn frame_roundtrip_and_rejects() {
        let mut buf = Vec::new();
        send_msg(&mut buf, MSG_HELLO, b"abc").unwrap();
        let (tag, p) = recv_msg(&mut Cursor::new(buf.clone())).unwrap();
        assert_eq!(tag, MSG_HELLO);
        assert_eq!(p, b"abc");

        let mut bad = buf.clone();
        bad[0] = b'X';
        assert!(recv_msg(&mut Cursor::new(bad)).is_err());
        let mut bad = buf.clone();
        bad[2] = 99;
        assert!(recv_msg(&mut Cursor::new(bad)).is_err());
        let mut bad = buf.clone();
        bad[3] = 0;
        assert!(recv_msg(&mut Cursor::new(bad)).is_err());
        let mut bad = buf.clone();
        bad[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(recv_msg(&mut Cursor::new(bad)).is_err());
        assert!(recv_msg(&mut Cursor::new(buf[..5].to_vec())).is_err());
        let mut tiny = Vec::new();
        assert!(send_msg(&mut tiny, 0, b"").is_err());
    }

    #[test]
    fn ot_roundtrip_and_wrong_choice() {
        let mut rng = Rng::seeded([3u8; 32]);
        for k in 0..8 {
            let bit = (k % 2) as u8;
            let (m0, m1) = rng.pair().unwrap();
            let req = ot_receiver_prepare(&mut rng, bit).unwrap();
            let reply = ot_sender_reply(&mut rng, &req.a_pub, &m0, &m1).unwrap();
            let got = ot_receiver_extract(&req, bit, &reply).unwrap();
            let want = if bit == 0 { m0 } else { m1 };
            assert_eq!(got, want);
            let other = ot_receiver_extract(&req, bit ^ 1, &reply).unwrap();
            assert_ne!(other, want);
        }
    }

    #[test]
    fn cert_roundtrip_and_rejects() {
        let mut rng = Rng::seeded([5u8; 32]);
        let (sk, vk) = keygen(&mut rng).unwrap();
        let fields = CertFields {
            model_sha256: "aa".repeat(32),
            netlist_sha256: "bb".repeat(32),
            table_sha256: "cc".repeat(32),
            ot_rounds: 24,
            server_nonce: "dd".repeat(16),
            client_nonce: "ee".repeat(16),
            ack_digest: "ff".repeat(32),
            transcript_sha256: "11".repeat(32),
        };
        let cert = sign_cert(&sk, &fields);
        verify_cert(&cert, &vk.to_bytes(), &fields).unwrap();
        let mut bad = fields.clone();
        bad.client_nonce = "00".repeat(16);
        assert!(verify_cert(&cert, &vk.to_bytes(), &bad).is_err());
        let wrong_vk = keygen(&mut rng).unwrap().1;
        assert!(verify_cert(&cert, &wrong_vk.to_bytes(), &fields).is_err());
        let tampered = cert.replace("sealed-inference-v2", "sealed-inference-v1");
        assert!(verify_cert(&tampered, &vk.to_bytes(), &fields).is_err());
    }

    #[test]
    fn hello_and_req_roundtrip() {
        let h = Hello {
            version: PROTOCOL_VERSION,
            server_nonce: [1u8; 16],
            model_sha256: [2u8; 32],
            netlist_sha256: [3u8; 32],
            pubkey: [4u8; 32],
        };
        let enc = h.encode();
        let dec = Hello::decode(&enc).unwrap();
        assert_eq!(dec.version, PROTOCOL_VERSION);
        assert_eq!(dec.server_nonce, [1u8; 16]);
        assert_eq!(dec.pubkey, [4u8; 32]);
        assert!(Hello::decode(&enc[..10]).is_err());
    }
}
