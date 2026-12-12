//! modelproof — proof-carrying model artifacts.
//!
//! A model is a directory of weights plus configuration. Today a
//! consumer has to trust that the directory it was handed is the one the
//! program was trained and certified against. This module makes that a
//! checkable proof obligation:
//!
//! ```cy
//! // @model model
//! param q0: frozen f16[16,16] @ "examples/model/layers_0.safetensors::model.layers.0.q.weight"
//! ```
//!
//! `certify` scans the directory named by `@model`, builds a canonical
//! manifest of every file and every safetensors tensor, commits to it
//! with one root, and verifies that each `param @ "file::tensor"`
//! declaration resolves to a tensor in the artifact with a compatible
//! dtype and shape. The claim lands in the certificate as
//! `model_artifact`; `certify --check` re-scans and re-derives it.
//!
//! `coyote-apple model prove <dir> -o model.proof.json` emits the
//! portable proof (manifest + root). `model verify proof.json --dir
//! <dir>` re-hashes the artifacts and checks every entry, so a flipped
//! weight byte, an extra file, a missing shard, or a rewritten header
//! breaks verification. `model inspect <dir>` prints the tensor table.
//!
//! Safetensors invariants enforced while scanning:
//!
//! - the header length fits the file and the header is valid JSON;
//! - every tensor's offsets are in range, ordered, non-overlapping, and
//!   cover the data section exactly;
//! - `product(shape) * dtype_size == offset span`;
//! - names are unique per file, and every tensor digest is recorded;
//! - if tensor names carry `layers.<N>.`, the set of layer indices is a
//!   contiguous cover starting at 0 (the shard set is total).

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Clone)]
struct FileProof {
    path: String,
    bytes: u64,
    sha256: String,
}

#[derive(Clone)]
struct TensorProof {
    file: String,
    name: String,
    dtype: String,
    shape: Vec<u64>,
    params: u64,
    bytes: u64,
    sha256: String,
}

pub struct Scan {
    root: String,
    total_bytes: u64,
    files: Vec<FileProof>,
    tensors: Vec<TensorProof>,
    params: u64,
    dtypes: BTreeMap<String, u64>,
    layers: BTreeMap<u64, BTreeSet<String>>,
}

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha_range(path: &Path, start: u64, len: u64) -> Result<String, String> {
    let mut f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    f.seek(SeekFrom::Start(start))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut left = len;
    while left > 0 {
        let want = (left as usize).min(buf.len());
        let n = f
            .read(&mut buf[..want])
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if n == 0 {
            return Err(format!("{}: truncated payload", path.display()));
        }
        h.update(&buf[..n]);
        left -= n as u64;
    }
    Ok(hex(&h.finalize()))
}

fn dtype_size(dt: &str) -> Option<u64> {
    Some(match dt {
        "F64" | "I64" | "U64" => 8,
        "F32" | "I32" | "U32" => 4,
        "F16" | "BF16" | "I16" | "U16" => 2,
        "I8" | "U8" | "BOOL" => 1,
        _ => return None,
    })
}

struct RawTensor {
    name: String,
    dtype: String,
    shape: Vec<u64>,
    start: u64,
    end: u64,
}

fn parse_safetensors(path: &Path) -> Result<(Vec<RawTensor>, u64, u64), String> {
    let len = std::fs::metadata(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .len();
    if len < 8 {
        return Err(format!("{}: shorter than a safetensors header", path.display()));
    }
    let mut f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut nb = [0u8; 8];
    f.read_exact(&mut nb)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let header_len = u64::from_le_bytes(nb);
    if header_len > len - 8 {
        return Err(format!(
            "{}: header length {header_len} exceeds file size {len}",
            path.display()
        ));
    }
    let mut hb = vec![0u8; header_len as usize];
    f.read_exact(&mut hb)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let v: Value = serde_json::from_slice(&hb)
        .map_err(|e| format!("{}: bad safetensors header: {e}", path.display()))?;
    let obj = v
        .as_object()
        .ok_or_else(|| format!("{}: header is not an object", path.display()))?;
    let data_start = 8 + header_len;
    let data_len = len - data_start;
    let mut out = Vec::new();
    for (name, ent) in obj {
        if name == "__metadata__" {
            continue;
        }
        let dtype = ent["dtype"]
            .as_str()
            .ok_or_else(|| format!("{}: tensor {name}: missing dtype", path.display()))?
            .to_string();
        let esz = dtype_size(&dtype)
            .ok_or_else(|| format!("{}: tensor {name}: unknown dtype {dtype}", path.display()))?;
        let shape: Vec<u64> = ent["shape"]
            .as_array()
            .ok_or_else(|| format!("{}: tensor {name}: missing shape", path.display()))?
            .iter()
            .map(|d| d.as_u64().unwrap_or(u64::MAX))
            .collect();
        if shape.iter().any(|&d| d == u64::MAX) {
            return Err(format!("{}: tensor {name}: bad shape", path.display()));
        }
        let offs = ent["data_offsets"]
            .as_array()
            .ok_or_else(|| format!("{}: tensor {name}: missing data_offsets", path.display()))?;
        if offs.len() != 2 {
            return Err(format!("{}: tensor {name}: data_offsets needs two entries", path.display()));
        }
        let start = offs[0].as_u64().unwrap_or(u64::MAX);
        let end = offs[1].as_u64().unwrap_or(u64::MAX);
        if start == u64::MAX || end == u64::MAX || end < start || end > data_len {
            return Err(format!(
                "{}: tensor {name}: offsets [{start}, {end}] outside data section {data_len}",
                path.display()
            ));
        }
        let elems: u64 = shape
            .iter()
            .try_fold(1u64, |a, &b| a.checked_mul(b))
            .ok_or_else(|| format!("{}: tensor {name}: shape overflows", path.display()))?;
        let want = elems
            .checked_mul(esz)
            .ok_or_else(|| format!("{}: tensor {name}: byte size overflows", path.display()))?;
        if end - start != want {
            return Err(format!(
                "{}: tensor {name}: span {} != {elems} elems * {esz} bytes",
                path.display(),
                end - start
            ));
        }
        out.push(RawTensor { name: name.clone(), dtype, shape, start, end });
    }
    // spans must be ordered, disjoint, and cover [0, data_len] exactly.
    out.sort_by_key(|t| t.start);
    let mut cursor = 0u64;
    for t in &out {
        if t.start != cursor {
            return Err(format!(
                "{}: data section is not a total cover at tensor {} (expected {}, got {})",
                path.display(),
                t.name,
                cursor,
                t.start
            ));
        }
        cursor = t.end;
    }
    if cursor != data_len {
        return Err(format!(
            "{}: data section has {} trailing bytes",
            path.display(),
            data_len - cursor
        ));
    }
    Ok((out, data_start, data_len))
}

fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for p in entries {
        let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let rel2 = if rel.is_empty() {
            name.to_string()
        } else {
            format!("{rel}/{name}")
        };
        let md = std::fs::symlink_metadata(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        if md.file_type().is_symlink() {
            return Err(format!("{}: symlinks are not accepted in a model artifact", p.display()));
        }
        if md.is_dir() {
            walk(&p, &rel2, out)?;
        } else if md.is_file() {
            out.push((rel2, p));
        }
    }
    Ok(())
}

fn layer_of(name: &str) -> Option<u64> {
    let idx = name.find("layers.")?;
    let rest = &name[idx + "layers.".len()..];
    let end = rest.find('.')?;
    rest[..end].parse().ok()
}

fn root_of(files: &[FileProof], tensors: &[TensorProof]) -> String {
    let mut s = String::from("cymodel-root/0.1\n");
    for f in files {
        s.push_str(&format!("f|{}|{}|{}\n", f.path, f.bytes, f.sha256));
    }
    for t in tensors {
        s.push_str(&format!(
            "t|{}|{}|{}|{}|{}|{}\n",
            t.file,
            t.name,
            t.dtype,
            t.shape.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(","),
            t.bytes,
            t.sha256
        ));
    }
    hex(&Sha256::digest(s.as_bytes()))
}

impl Scan {
    fn files_json(&self) -> Vec<Value> {
        self.files
            .iter()
            .map(|f| json!({"path": f.path, "bytes": f.bytes, "sha256": f.sha256}))
            .collect()
    }
    fn tensors_json(&self) -> Vec<Value> {
        self.tensors
            .iter()
            .map(|t| {
                json!({
                    "file": t.file, "name": t.name, "dtype": t.dtype,
                    "shape": t.shape, "params": t.params,
                    "bytes": t.bytes, "sha256": t.sha256,
                })
            })
            .collect()
    }
    fn layers_json(&self) -> Value {
        if self.layers.is_empty() {
            return Value::Null;
        }
        let cover: Vec<u64> = self.layers.keys().copied().collect();
        let contiguous = cover.iter().enumerate().all(|(i, &l)| l == i as u64);
        let shards: serde_json::Map<String, Value> = self
            .layers
            .iter()
            .map(|(l, fs)| {
                (
                    l.to_string(),
                    json!(fs.iter().cloned().collect::<Vec<_>>()),
                )
            })
            .collect();
        json!({
            "cover": cover,
            "contiguous": contiguous,
            "shards": shards,
            "count": cover.len(),
        })
    }
    fn manifest(&self) -> Value {
        json!({
            "root": self.root,
            "total_bytes": self.total_bytes,
            "files": self.files_json(),
            "tensors": self.tensors_json(),
            "params": self.params,
            "dtypes": self.dtypes,
            "layers": self.layers_json(),
        })
    }
}

/// Scan a model artifact directory and validate every structure.
pub fn scan(dir: &Path) -> Result<Scan, String> {
    if !dir.is_dir() {
        return Err(format!("{}: not a directory", dir.display()));
    }
    let mut list = Vec::new();
    walk(dir, "", &mut list)?;
    if list.is_empty() {
        return Err(format!("{}: no artifacts", dir.display()));
    }
    let mut files = Vec::new();
    let mut tensors = Vec::new();
    let mut params = 0u64;
    let mut total_bytes = 0u64;
    let mut dtypes: BTreeMap<String, u64> = BTreeMap::new();
    let mut layers: BTreeMap<u64, BTreeSet<String>> = BTreeMap::new();
    for (rel, path) in list {
        let len = std::fs::metadata(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .len();
        total_bytes += len;
        let sha = sha_range(&path, 0, len)?;
        files.push(FileProof { path: rel.clone(), bytes: len, sha256: sha });
        if rel.ends_with(".safetensors") {
            let (raw, data_start, _data_len) = parse_safetensors(&path)?;
            for t in raw {
                let payload = sha_range(&path, data_start + t.start, t.end - t.start)?;
                let elems: u64 = t.shape.iter().product();
                params += elems;
                *dtypes.entry(t.dtype.clone()).or_insert(0) += 1;
                if let Some(l) = layer_of(&t.name) {
                    layers.entry(l).or_default().insert(rel.clone());
                }
                tensors.push(TensorProof {
                    file: rel.clone(),
                    name: t.name,
                    dtype: t.dtype,
                    shape: t.shape,
                    params: elems,
                    bytes: t.end - t.start,
                    sha256: payload,
                });
            }
        }
    }
    tensors.sort_by(|a, b| (&a.file, &a.name).cmp(&(&b.file, &b.name)));
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let root = root_of(&files, &tensors);
    Ok(Scan { root, total_bytes, files, tensors, params, dtypes, layers })
}

// ---------------------------------------------------------------------------
// param binding
// ---------------------------------------------------------------------------

fn split_src(src: &str) -> Option<(&str, &str)> {
    let (path, spec) = src.split_once("::")?;
    let tensor = match spec.split_once('[') {
        Some((t, _)) => t,
        None => spec,
    };
    Some((path, tensor))
}

fn resolve_rel(base: &Path, art: &Path, p: &str) -> Option<String> {
    let cands = [base.join(p), PathBuf::from(p)];
    for c in cands {
        if c.is_file() {
            let ca = std::fs::canonicalize(&c).ok()?;
            let aa = std::fs::canonicalize(art).ok()?;
            if let Ok(rel) = ca.strip_prefix(&aa) {
                return Some(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    None
}

fn dtype_ok(decl: &coyote::ast::DType, art: &str) -> bool {
    use coyote::ast::DType;
    match decl {
        DType::F16 => art == "F16" || art == "BF16",
        DType::F32 => art == "F32",
        DType::I32 => art == "I32",
        DType::I64 => art == "I64",
        DType::Q4 => art == "U8" || art == "Q4",
    }
}

fn shape_ok(ty: &coyote::ast::Ty, slice: bool, art: &[u64]) -> (bool, bool) {
    use coyote::ast::Dim;
    if ty.dims.iter().any(|d| matches!(d, Dim::Name(_))) {
        return (true, false);
    }
    let dims: Vec<u64> = ty
        .dims
        .iter()
        .filter_map(|d| match d {
            Dim::Lit(n) if *n >= 0 => Some(*n as u64),
            _ => None,
        })
        .collect();
    if slice {
        // a sliced 1-D read: compare the declared element count with the
        // tensor's rank-1 width.
        if art.len() != 1 {
            return (false, true);
        }
        let want: u64 = dims.iter().product();
        return (want == art[0], true);
    }
    (dims == art, true)
}

fn directive(src: &str) -> Result<Option<String>, String> {
    for line in src.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("//") else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(tail) = rest.strip_prefix("@model") else {
            continue;
        };
        if !tail.is_empty() && !tail.starts_with(|c: char| c.is_whitespace()) {
            continue;
        }
        let tail = tail.trim();
        if tail.is_empty() {
            return Err("@model needs a directory".into());
        }
        let p = tail.trim_matches('"').trim_matches('\'');
        return Ok(Some(p.to_string()));
    }
    Ok(None)
}

fn bind_params(
    ast: &coyote::ast::Program,
    base: &Path,
    art: &Path,
    s: &Scan,
) -> (bool, Vec<Value>, Vec<Value>) {
    use coyote::ast::Decl;
    let mut bindings = Vec::new();
    let mut violations = Vec::new();
    let mut held = true;
    for d in &ast.decls {
        let Decl::Param { name, ty, src, .. } = d else {
            continue;
        };
        let Some(ssrc) = src else {
            continue;
        };
        let Some((p, tensor)) = split_src(&ssrc.v) else {
            held = false;
            violations.push(json!({
                "kind": "param_source",
                "param": name.v,
                "detail": format!("source {:?} is not \"file::tensor\"", ssrc.v),
            }));
            continue;
        };
        let slice = ssrc.v.split_once('[').is_some();
        let Some(rel) = resolve_rel(base, art, p) else {
            held = false;
            violations.push(json!({
                "kind": "param_outside_artifact",
                "param": name.v,
                "detail": format!("source file {p} is not inside the @model artifact"),
            }));
            continue;
        };
        let Some(t) = s.tensors.iter().find(|t| t.file == rel && t.name == tensor) else {
            held = false;
            violations.push(json!({
                "kind": "param_missing_tensor",
                "param": name.v,
                "detail": format!("{rel}::{tensor} is not in the artifact"),
            }));
            continue;
        };
        let dt_ok = dtype_ok(&ty.v.dt, &t.dtype);
        let (sh_ok, shape_checked) = shape_ok(&ty.v, slice, &t.shape);
        let ok = dt_ok && sh_ok;
        if !ok {
            held = false;
            violations.push(json!({
                "kind": "param_mismatch",
                "param": name.v,
                "detail": format!(
                    "declared {:?} {:?} vs artifact {} {:?}",
                    ty.v.dt, ty.v.dims, t.dtype, t.shape
                ),
            }));
        }
        bindings.push(json!({
            "param": name.v,
            "source": ssrc.v,
            "file": rel,
            "tensor": tensor,
            "declared": {"dtype": format!("{:?}", ty.v.dt), "dims": ty.v.dims.len()},
            "artifact": {"dtype": t.dtype, "shape": t.shape, "bytes": t.bytes},
            "dtype_ok": dt_ok,
            "shape_ok": sh_ok,
            "shape_checked": shape_checked,
            "slice": slice,
            "held": ok,
        }));
    }
    (held, bindings, violations)
}

/// `@model <dir>` claim for `certify`.
pub fn claim(
    src: &str,
    ast: &coyote::ast::Program,
    base: &Path,
) -> Result<(bool, Value), String> {
    let Some(path) = directive(src)? else {
        return Ok((true, json!({"held": true, "note": "no @model declared"})));
    };
    let art = if base.join(&path).is_dir() {
        base.join(&path)
    } else {
        PathBuf::from(&path)
    };
    let s = match scan(&art) {
        Ok(s) => s,
        Err(e) => {
            return Ok((
                false,
                json!({
                    "held": false,
                    "dir": path,
                    "error": e,
                    "note": "the declared model artifact could not be scanned",
                }),
            ))
        }
    };
    let layers_ok = s
        .layers
        .keys()
        .copied()
        .enumerate()
        .all(|(i, l)| l == i as u64);
    let (bind_ok, bindings, mut violations) = bind_params(ast, base, &art, &s);
    if !layers_ok {
        violations.push(json!({
            "kind": "layer_cover",
            "detail": "layer shard indices are not a contiguous cover from 0",
        }));
    }
    let held = bind_ok && layers_ok;
    let mut m = s.manifest();
    m["dir"] = json!(path);
    m["held"] = json!(held);
    m["bindings"] = json!(bindings);
    m["violations"] = json!(violations);
    m["note"] = json!(if held {
        "the artifact is fully hashed and every param declaration resolves to a compatible tensor"
    } else {
        "the model artifact changed, is structurally invalid, or a param does not bind"
    });
    Ok((held, m))
}

// ---------------------------------------------------------------------------
// portable proof + verb
// ---------------------------------------------------------------------------

fn proof_json(dir: &Path, s: &Scan) -> Value {
    let mut m = s.manifest();
    m["spec"] = json!("cymodel-proof/0.1");
    m["toolchain"] = json!({
        "crate": "coyote-apple",
        "version": env!("CARGO_PKG_VERSION"),
    });
    m["dir"] = json!(dir.display().to_string());
    m["note"] = json!(
        "the manifest is the proof: root commits to every file digest and every tensor digest; verify re-hashes the artifact tree and compares every entry"
    );
    m
}

fn get_u64(v: &Value, k: &str) -> u64 {
    v[k].as_u64().unwrap_or(u64::MAX)
}

fn compare(proof: &Value, fresh: &Value) -> Vec<String> {
    let mut diffs = Vec::new();
    if proof["root"] != fresh["root"] {
        diffs.push(format!(
            "root: proof {} vs artifact {}",
            proof["root"].as_str().unwrap_or("?"),
            fresh["root"].as_str().unwrap_or("?")
        ));
    }
    if get_u64(proof, "params") != get_u64(fresh, "params") {
        diffs.push("parameter count differs".into());
    }
    if get_u64(proof, "total_bytes") != get_u64(fresh, "total_bytes") {
        diffs.push("total byte count differs".into());
    }
    let pf = proof["files"].as_array().cloned().unwrap_or_default();
    let ff = fresh["files"].as_array().cloned().unwrap_or_default();
    if pf.len() != ff.len() {
        diffs.push(format!("file count: proof {} vs artifact {}", pf.len(), ff.len()));
    }
    for f in &ff {
        let name = f["path"].as_str().unwrap_or("?");
        match pf.iter().find(|p| p["path"] == f["path"]) {
            None => diffs.push(format!("{name}: missing from proof")),
            Some(p) if p["sha256"] != f["sha256"] || p["bytes"] != f["bytes"] => {
                diffs.push(format!("{name}: digest or size differs"));
            }
            _ => {}
        }
    }
    for p in &pf {
        let name = p["path"].as_str().unwrap_or("?");
        if !ff.iter().any(|f| f["path"] == p["path"]) {
            diffs.push(format!("{name}: present in proof, absent from artifact"));
        }
    }
    let pt = proof["tensors"].as_array().cloned().unwrap_or_default();
    let ft = fresh["tensors"].as_array().cloned().unwrap_or_default();
    if pt.len() != ft.len() {
        diffs.push(format!("tensor count: proof {} vs artifact {}", pt.len(), ft.len()));
    }
    for t in &ft {
        let key = format!(
            "{}::{}",
            t["file"].as_str().unwrap_or("?"),
            t["name"].as_str().unwrap_or("?")
        );
        match pt.iter().find(|p| p["file"] == t["file"] && p["name"] == t["name"]) {
            None => diffs.push(format!("{key}: missing from proof")),
            Some(p) if p["sha256"] != t["sha256"] || p["shape"] != t["shape"] => {
                diffs.push(format!("{key}: tensor digest or shape differs"));
            }
            _ => {}
        }
    }
    if proof["dtypes"] != fresh["dtypes"] {
        diffs.push("dtype histogram differs".into());
    }
    if proof["layers"] != fresh["layers"] {
        diffs.push("layer cover differs".into());
    }
    diffs
}

fn print_summary(s: &Scan, dir: &Path) {    println!(
        "  {} files · {} tensors · {} params · {:.1} MiB",
        s.files.len(),
        s.tensors.len(),
        s.params,
        s.total_bytes as f64 / (1024.0 * 1024.0)
    );
    let dts: Vec<String> = s.dtypes.iter().map(|(d, n)| format!("{d}×{n}")).collect();
    println!("  dtypes: {}", dts.join(", "));
    if !s.layers.is_empty() {
        let cover: Vec<String> = s.layers.keys().map(|l| l.to_string()).collect();
        let contiguous = s
            .layers
            .keys()
            .copied()
            .enumerate()
            .all(|(i, l)| l == i as u64);
        println!(
            "  layers: [{}] · {} shards · cover {}",
            cover.join(", "),
            s.layers.values().map(|v| v.len()).sum::<usize>(),
            if contiguous { "✓" } else { "✗ not contiguous" }
        );
    }
    println!("  root: {}", s.root);
    println!("  dir:  {}", dir.display());
}

/// `model gen <dir>` — write a small deterministic artifact so the
/// example and the tests have something to prove without shipping
/// multi-gigabyte checkpoints in git.
fn gen(dir: &Path, layers: u64) -> Result<(), String> {
    if dir.exists() && !dir.is_dir() {
        return Err(format!("{}: exists and is not a directory", dir.display()));
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut mix = |seed: u64, n: usize| -> Vec<f32> {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
        (0..n)
            .map(|_| {
                x ^= x >> 30;
                x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
                x ^= x >> 27;
                ((x >> 40) as f32 / (1u64 << 24) as f32) - 0.5
            })
            .collect()
    };
    for l in 0..layers {
        let q = mix(0x1000 + l, 16);
        let k = mix(0x2000 + l, 16);
        let mut buf = crate::stfile::safetensors_multi(&[
            (format!("model.layers.{l}.q"), vec![4, 4], q, false),
            (format!("model.layers.{l}.k"), vec![4, 4], k, false),
        ]);
        // safetensors_multi writes one header per file already.
        std::fs::write(dir.join(format!("layers_{l}.safetensors")), &mut buf)
            .map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let cfg = json!({"arch": "cy-proof-tiny", "layers": layers, "hidden": 4});
    std::fs::write(
        dir.join("config.json"),
        serde_json::to_string_pretty(&cfg).unwrap(),
    )
    .map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(())
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(cmd) = args.first() else {
        eprintln!("usage: coyote-apple model gen <dir> [--layers N] | prove <dir> [-o proof.json] | verify <proof.json> [--dir D] | inspect <dir>");
        return Err(2);
    };
    let json_out = args.iter().any(|a| a == "--json");
    let files: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with('-')).collect();
    let flag = |name: &str| -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let r = (|| -> Result<(), String> {
        match cmd.as_str() {
            "inspect" => {
                let dir = files.first().ok_or("model inspect needs a directory")?;
                let dir = PathBuf::from(dir.as_str());
                let s = scan(&dir)?;
                if json_out {
                    println!("{}", serde_json::to_string_pretty(&proof_json(&dir, &s)).unwrap());
                } else {
                    println!("model — {}", dir.display());
                    print_summary(&s, &dir);
                    for t in &s.tensors {
                        println!(
                            "  {:<44} {:<5} {:?}",
                            format!("{}::{}", t.file, t.name),
                            t.dtype,
                            t.shape
                        );
                    }
                }
                Ok(())
            }
            "prove" => {
                let dir = files.first().ok_or("model prove needs a directory")?;
                let dir = PathBuf::from(dir.as_str());
                let s = scan(&dir)?;
                let p = proof_json(&dir, &s);
                let text = serde_json::to_string_pretty(&p).unwrap();
                match flag("-o").or_else(|| flag("--out")) {
                    Some(out) => {
                        std::fs::write(&out, &text).map_err(|e| format!("{out}: {e}"))?;
                        println!("✓ proof → {out}");
                        print_summary(&s, &dir);
                        println!("  proof sha256: {}", hex(&Sha256::digest(text.as_bytes())));
                    }
                    None => println!("{text}"),
                }
                Ok(())
            }
            "verify" => {
                let pf = files.first().ok_or("model verify needs a proof file")?;
                let text = std::fs::read_to_string(pf).map_err(|e| format!("{pf}: {e}"))?;
                let proof: Value =
                    serde_json::from_str(&text).map_err(|e| format!("{pf}: {e}"))?;
                if proof["spec"] != "cymodel-proof/0.1" {
                    return Err(format!("{pf}: not a cymodel-proof/0.1 file"));
                }
                let dir = match flag("--dir") {
                    Some(d) => PathBuf::from(d),
                    None => Path::new(pf)
                        .parent()
                        .map(|p| p.to_path_buf())
                        .unwrap_or_else(|| PathBuf::from(".")),
                };
                let s = scan(&dir)?;
                let fresh = proof_json(&dir, &s);
                let diffs = compare(&proof, &fresh);
                if diffs.is_empty() {
                    println!("✓ verified — {}", pf);
                    print_summary(&s, &dir);
                    println!("  every file and tensor matches the proof");
                    Ok(())
                } else {
                    println!("✗ proof does not match the artifacts — {}", pf);
                    for d in &diffs {
                        println!("  ✗ {d}");
                    }
                    Err(format!("{} mismatches", diffs.len()))
                }
            }
            "gen" => {
                let dir = files.first().ok_or("model gen needs a directory")?;
                let layers = flag("--layers")
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(2);
                if layers == 0 {
                    return Err("--layers must be positive".into());
                }
                gen(Path::new(dir.as_str()), layers)?;
                println!("✓ generated {layers} layer shards → {dir}");
                Ok(())
            }
            other => Err(format!("unknown model command `{other}`")),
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
    use crate::stfile::safetensors_f32;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "coyote-model-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn write_model(dir: &Path) {
        let mut a = Vec::new();
        a.extend_from_slice(&safetensors_f32("model.layers.0.q", &[2, 2], &[1.0, 2.0, 3.0, 4.0]));
        // safetensors_f32 is single-tensor; concatenate another header on
        // its own would break coverage, so each file is one tensor.
        std::fs::write(dir.join("layers_0.safetensors"), &a).unwrap();
        let b = safetensors_f32("model.layers.1.q", &[2, 2], &[5.0, 6.0, 7.0, 8.0]);
        std::fs::write(dir.join("layers_1.safetensors"), &b).unwrap();
        std::fs::write(dir.join("config.json"), b"{\"layers\": 2}").unwrap();
    }

    #[test]
    fn scan_hashes_and_covers_layers() {
        let d = tmp("scan");
        write_model(&d);
        let s = scan(&d).unwrap();
        assert_eq!(s.files.len(), 3);
        assert_eq!(s.tensors.len(), 2);
        assert_eq!(s.params, 8);
        assert_eq!(s.layers.keys().copied().collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!(s.root.len(), 64);
    }

    #[test]
    fn tampered_weight_breaks_the_root() {
        let d = tmp("tamper");
        write_model(&d);
        let before = scan(&d).unwrap();
        let p = d.join("layers_1.safetensors");
        let mut b = std::fs::read(&p).unwrap();
        let n = b.len();
        b[n - 1] ^= 1;
        std::fs::write(&p, b).unwrap();
        let after = scan(&d).unwrap();
        assert_ne!(before.root, after.root);
        let proof = proof_json(&d, &before);
        let diffs = compare(&proof, &proof_json(&d, &after));
        assert!(!diffs.is_empty(), "a flipped byte must be caught");
    }

    #[test]
    fn extra_file_breaks_completeness() {
        let d = tmp("extra");
        write_model(&d);
        let before = scan(&d).unwrap();
        std::fs::write(d.join("smuggled.bin"), b"x").unwrap();
        let after = scan(&d).unwrap();
        let diffs = compare(&proof_json(&d, &before), &proof_json(&d, &after));
        assert!(diffs.iter().any(|x| x.contains("file count")), "{diffs:?}");
    }

    #[test]
    fn bad_offsets_are_rejected() {
        let d = tmp("bad");
        let mut b = safetensors_f32("w", &[2], &[1.0, 2.0]);
        // header length is fine; corrupt the first offset by rewriting the
        // JSON header in place with a span that is too short.
        let n = u64::from_le_bytes(b[..8].try_into().unwrap()) as usize;
        let h = String::from_utf8_lossy(&b[8..8 + n]).to_string();
        let bad = h.replace("\"data_offsets\":[0, 8]", "\"data_offsets\":[0, 4]");
        let bad = format!("{bad:width$}", width = n);
        b[8..8 + n].copy_from_slice(bad.as_bytes());
        std::fs::write(d.join("w.safetensors"), &b).unwrap();
        assert!(scan(&d).is_err());
    }

    #[test]
    fn param_binding_checks_shape_and_dtype() {
        let d = tmp("bind");
        write_model(&d);
        let art = d.join("layers_0.safetensors");
        let src = format!(
            "// @model {}\nparam q: frozen f32[2,2] @ \"{}::model.layers.0.q\"\nhost fn main() -> i64 {{ return 0; }}",
            d.display(),
            art.display()
        );
        let ast = coyote::parser::parse(&src).unwrap();
        let (held, claim) = claim(&src, &ast, Path::new(".")).unwrap();
        assert!(held, "{claim}");
        assert_eq!(claim["bindings"][0]["dtype_ok"], true);
        assert_eq!(claim["bindings"][0]["shape_ok"], true);
    }

    #[test]
    fn param_binding_rejects_a_wrong_shape() {
        let d = tmp("badbind");
        write_model(&d);
        let art = d.join("layers_0.safetensors");
        let src = format!(
            "// @model {}\nparam q: frozen f16[3,2] @ \"{}::model.layers.0.q\"\nhost fn main() -> i64 {{ return 0; }}",
            d.display(),
            art.display()
        );
        let ast = coyote::parser::parse(&src).unwrap();
        let (held, claim) = claim(&src, &ast, Path::new(".")).unwrap();
        assert!(!held, "{claim}");
        assert!(claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["kind"] == "param_mismatch"));
    }

    #[test]
    fn non_contiguous_layer_cover_fails() {
        let d = tmp("gap");
        write_model(&d);
        // rename layer 1's file and tensor so the cover is {0, 2}
        let p = d.join("layers_1.safetensors");
        let b = crate::stfile::safetensors_f32("model.layers.2.q", &[2, 2], &[5.0, 6.0, 7.0, 8.0]);
        std::fs::write(d.join("layers_2.safetensors"), b).unwrap();
        std::fs::remove_file(p).unwrap();
        let s = scan(&d).unwrap();
        assert_eq!(s.layers.keys().copied().collect::<Vec<_>>(), vec![0, 2]);
        let src = format!(
            "// @model {}\nhost fn main() -> i64 {{ return 0; }}",
            d.display()
        );
        let ast = coyote::parser::parse(&src).unwrap();
        let (held, claim) = claim(&src, &ast, Path::new(".")).unwrap();
        assert!(!held, "{claim}");
        assert!(claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["kind"] == "layer_cover"));
    }

    #[test]
    fn param_outside_artifact_is_rejected() {
        let d = tmp("outside");
        write_model(&d);
        let src = format!(
            "// @model {}\nparam q: frozen f32[2,2] @ \"elsewhere.bin::q\"\nhost fn main() -> i64 {{ return 0; }}",
            d.display()
        );
        let ast = coyote::parser::parse(&src).unwrap();
        let (held, claim) = claim(&src, &ast, Path::new(".")).unwrap();
        assert!(!held, "{claim}");
        assert!(claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["kind"] == "param_outside_artifact"));
    }

    #[test]
    fn no_directive_is_vacuous() {
        let src = "host fn main() -> i64 { return 0; }";
        let ast = coyote::parser::parse(src).unwrap();
        let (held, claim) = claim(src, &ast, Path::new(".")).unwrap();
        assert!(held);
        assert_eq!(claim["note"], "no @model declared");
    }
}
