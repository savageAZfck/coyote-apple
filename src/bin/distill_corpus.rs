//! distill_corpus — project teacher top-k logprobs into the student
//! vocabulary and emit a corpus safetensors with SOFT `tgts` rows.
//!
//! Pipeline position (see cy4b/DISTILL.md):
//!   BadAppleTeacher score → scores.safetensors
//!   distill_corpus        → corpus.safetensors (seq/tgts/cemb)
//!
//! Alignment rule (v1, byte-exact):
//!   * Student token j+1 spans bytes [a,b) of the source text.
//!   * A teacher distribution is usable at that position iff some
//!     teacher token STARTS exactly at byte `a` — then the byte
//!     prefix [0,a) is identical for both tokenizers, so the
//!     teacher's next-token distribution is a valid predictive
//!     distribution over byte-continuations from `a`.
//!   * Each teacher top-k candidate decodes to a byte fragment;
//!     re-encoding that fragment with the STUDENT tokenizer and
//!     taking its first token id gives the student-vocab id that
//!     continuation begins with. Mass accumulates by logsumexp.
//!   * Positions with no teacher boundary fall back to one-hot
//!     (the proven hard-label behaviour); fully unmapped aligned
//!     positions also fall back.
//!
//! `cemb` is copied verbatim from an existing corpus safetensors
//! so the frozen embedding table is bit-identical to what the
//! organism already trains against.
//!
//! Usage:
//!   distill_corpus --scores scores.safetensors --texts texts.jsonl \
//!     --student-tokenizer cy4b/tokenizer.json \
//!     --teacher-tokenizer <qwen snapshot>/tokenizer.json \
//!     --student-vocab 3103 --cemb-from own4b_gpu3.corpus.safetensors \
//!     --out distill14b.corpus.safetensors --report report.json

use serde_json::json;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};

// ---------- minimal safetensors reader (F32/F16 → f32) ----------

#[derive(Clone)]
struct Loc {
    off: u64,
    len: u64,
    shape: Vec<usize>,
    dtype: String,
}

struct St {
    file: File,
    index: HashMap<String, Loc>,
}

fn json_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":\"");
    let i = obj.find(&pat)? + pat.len();
    let j = obj[i..].find('"')? + i;
    Some(obj[i..j].to_string())
}

fn json_nums(obj: &str, key: &str) -> Vec<i64> {
    let pat = format!("\"{key}\":[");
    let Some(i) = obj.find(&pat).map(|p| p + pat.len()) else {
        return Vec::new();
    };
    let Some(j) = obj[i..].find(']') else {
        return Vec::new();
    };
    obj[i..i + j]
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect()
}

impl St {
    fn load(path: &str) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|e| format!("{path}: {e}"))?;
        let mut lb = [0u8; 8];
        file.read_exact(&mut lb).map_err(|e| e.to_string())?;
        let hlen = u64::from_le_bytes(lb) as usize;
        let mut head = vec![0u8; hlen];
        file.read_exact(&mut head).map_err(|e| e.to_string())?;
        let head = String::from_utf8(head).map_err(|e| e.to_string())?;
        let base = 8 + hlen as u64;
        let mut index = HashMap::new();
        let bytes = head.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'"' {
                let Some(end) = head[i + 1..].find('"').map(|e| i + 1 + e) else {
                    break;
                };
                let name = head[i + 1..end].to_string();
                i = end + 1;
                while i < bytes.len() && (bytes[i] == b':' || bytes[i] == b' ') {
                    i += 1;
                }
                if i >= bytes.len() || bytes[i] != b'{' {
                    continue;
                }
                let start = i;
                let mut depth = 0;
                while i < bytes.len() {
                    match bytes[i] {
                        b'{' => depth += 1,
                        b'}' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                }
                let obj = &head[start..=i];
                i += 1;
                if name == "__metadata__" {
                    continue;
                }
                let dt = json_str(obj, "dtype").unwrap_or_default();
                let shape: Vec<usize> = json_nums(obj, "shape")
                    .iter()
                    .map(|&v| v as usize)
                    .collect();
                let offs = json_nums(obj, "data_offsets");
                if offs.len() == 2 {
                    index.insert(
                        name,
                        Loc {
                            off: base + offs[0] as u64,
                            len: (offs[1] - offs[0]) as u64,
                            shape,
                            dtype: dt,
                        },
                    );
                }
            } else {
                i += 1;
            }
        }
        Ok(St { file, index })
    }

    /// whole tensor → f32 (F32 passthrough, F16 widened). Integer
    /// payloads are widened too (scores ids arrive as F32 anyway).
    fn tensor_f32(&self, name: &str) -> Result<Vec<f32>, String> {
        let loc = self
            .index
            .get(name)
            .ok_or_else(|| format!("safetensors: missing {name}"))?;
        let mut buf = vec![0u8; loc.len as usize];
        let mut f = self.file.try_clone().map_err(|e| e.to_string())?;
        f.seek(SeekFrom::Start(loc.off))
            .map_err(|e| e.to_string())?;
        f.read_exact(&mut buf).map_err(|e| e.to_string())?;
        let n: usize = loc.shape.iter().product();
        match loc.dtype.as_str() {
            "F32" => Ok(buf
                .chunks_exact(4)
                .take(n)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect()),
            "F16" => Ok(buf
                .chunks_exact(2)
                .take(n)
                .map(|c| half::f16::from_le_bytes([c[0], c[1]]).to_f32())
                .collect()),
            "I32" | "I64" => {
                // ids stored as ints — widen to f32 (exact < 2^24)
                if loc.dtype == "I32" {
                    Ok(buf
                        .chunks_exact(4)
                        .take(n)
                        .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f32)
                        .collect())
                } else {
                    Ok(buf
                        .chunks_exact(8)
                        .take(n)
                        .map(|c| i64::from_le_bytes([
                            c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7],
                        ]) as f32)
                        .collect())
                }
            }
            other => Err(format!("safetensors: unsupported dtype {other} for {name}")),
        }
    }

    fn tensor_bytes(&self, name: &str) -> Result<Vec<u8>, String> {
        let loc = self
            .index
            .get(name)
            .ok_or_else(|| format!("safetensors: missing {name}"))?;
        let mut buf = vec![0u8; loc.len as usize];
        let mut f = self.file.try_clone().map_err(|e| e.to_string())?;
        f.seek(SeekFrom::Start(loc.off))
            .map_err(|e| e.to_string())?;
        f.read_exact(&mut buf).map_err(|e| e.to_string())?;
        Ok(buf)
    }
}

// ---------- main ----------

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut scores_path = String::new();
    let mut texts_path = String::new();
    let mut student_tok_path = String::new();
    let mut teacher_tok_path = String::new();
    let mut student_vocab = 0usize;
    let mut cemb_from = String::new();
    let mut out_path = String::new();
    let mut report_path = String::new();
    let mut topk_cap = 256usize;
    let mut soft_first = false;
    let mut i = 1;
    while i < args.len() {
        let v = |i: usize| -> String {
            args.get(i + 1).cloned().unwrap_or_default()
        };
        match args[i].as_str() {
            "--scores" => {
                scores_path = v(i);
                i += 1;
            }
            "--texts" => {
                texts_path = v(i);
                i += 1;
            }
            "--student-tokenizer" => {
                student_tok_path = v(i);
                i += 1;
            }
            "--teacher-tokenizer" => {
                teacher_tok_path = v(i);
                i += 1;
            }
            "--student-vocab" => {
                student_vocab = v(i).parse().unwrap_or(0);
                i += 1;
            }
            "--cemb-from" => {
                cemb_from = v(i);
                i += 1;
            }
            "--out" => {
                out_path = v(i);
                i += 1;
            }
            "--report" => {
                report_path = v(i);
                i += 1;
            }
            "--topk-cap" => {
                topk_cap = v(i).parse().unwrap_or(topk_cap);
                i += 1;
            }
            "--soft-first" => {
                soft_first = true;
            }
            _ => {
                eprintln!("unknown arg {}", args[i]);
                std::process::exit(2);
            }
        }
        i += 1;
    }
    if scores_path.is_empty()
        || texts_path.is_empty()
        || student_tok_path.is_empty()
        || teacher_tok_path.is_empty()
        || student_vocab == 0
        || cemb_from.is_empty()
        || out_path.is_empty()
    {
        eprintln!(
            "usage: distill_corpus --scores F --texts F --student-tokenizer F \
             --teacher-tokenizer F --student-vocab N --cemb-from F --out F \
             [--report F] [--topk-cap K] [--soft-first]"
        );
        std::process::exit(2);
    }

    // ---- load scores ----
    let st = St::load(&scores_path).unwrap_or_else(|e| panic!("scores: {e}"));
    let text_id = st.tensor_f32("text_id").expect("text_id");
    let pos = st.tensor_f32("pos").expect("pos");
    let topk_ids = st.tensor_f32("topk_ids").expect("topk_ids");
    let topk_logp = st.tensor_f32("topk_logp").expect("topk_logp");
    let k_dim = *st
        .index
        .get("topk_ids")
        .expect("topk_ids loc")
        .shape
        .get(1)
        .unwrap_or(&0) as usize;
    let p_total = text_id.len();
    eprintln!("scores: {p_total} positions, topk K={k_dim}");

    // group positions by text_id → row indices sorted by pos
    let mut by_text: HashMap<u32, Vec<usize>> = HashMap::new();
    for r in 0..p_total {
        by_text
            .entry(text_id[r] as u32)
            .or_default()
            .push(r);
    }
    for rows in by_text.values_mut() {
        rows.sort_by(|&a, &b| pos[a].partial_cmp(&pos[b]).unwrap());
    }

    // ---- load tokenizers ----
    let student_tok = tokenizers::Tokenizer::from_file(&student_tok_path)
        .unwrap_or_else(|e| panic!("student tokenizer {student_tok_path}: {e}"));
    let teacher_tok = tokenizers::Tokenizer::from_file(&teacher_tok_path)
        .unwrap_or_else(|e| panic!("teacher tokenizer {teacher_tok_path}: {e}"));

    // teacher token decode cache: teacher_id → student first-token id
    // (None = unmappable). Keyed by teacher id; fragment re-encode is
    // context-free so the mapping is global across positions/texts.
    let mut frag_cache: HashMap<u32, Option<u32>> = HashMap::new();
    let student_first_of_teacher = |tid: u32,
                                    cache: &mut HashMap<u32, Option<u32>>,
                                    tt: &tokenizers::Tokenizer,
                                    st_tok: &tokenizers::Tokenizer|
     -> Option<u32> {
        if let Some(v) = cache.get(&tid) {
            return *v;
        }
        let v = (|| -> Option<u32> {
            let frag = tt.decode(&[tid], false).ok()?;
            if frag.is_empty() {
                return None;
            }
            let enc = st_tok.encode(frag.as_str(), false).ok()?;
            enc.get_ids().first().map(|&x| x as u32)
        })();
        cache.insert(tid, v);
        v
    };

    // ---- load texts ----
    let tdata = std::fs::read_to_string(&texts_path)
        .unwrap_or_else(|e| panic!("texts {texts_path}: {e}"));
    struct TIn {
        id: u32,
        text: String,
    }
    let mut texts: Vec<TIn> = Vec::new();
    for line in tdata.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
            if let (Some(id), Some(text)) = (
                v.get("id").and_then(|x| x.as_u64()),
                v.get("text").and_then(|x| x.as_str()),
            ) {
                texts.push(TIn {
                    id: id as u32,
                    text: text.to_string(),
                });
                continue;
            }
        }
        // bare text line → positional id
        texts.push(TIn {
            id: texts.len() as u32,
            text: line.to_string(),
        });
    }
    eprintln!("texts: {}", texts.len());

    // ---- cemb: copy verbatim from existing corpus ----
    let cst = St::load(&cemb_from).unwrap_or_else(|e| panic!("cemb-from: {e}"));
    let cemb_bytes = cst
        .tensor_bytes("cemb")
        .unwrap_or_else(|e| panic!("cemb-from cemb: {e}"));
    let cemb_loc = cst.index.get("cemb").unwrap().clone();
    let (v_dim, d_dim) = (
        *cemb_loc.shape.get(0).unwrap_or(&0),
        *cemb_loc.shape.get(1).unwrap_or(&0),
    );
    assert_eq!(v_dim, student_vocab, "cemb vocab {v_dim} != --student-vocab {student_vocab}");
    let cemb_f32: Vec<f32> = cemb_bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    eprintln!("cemb: [{v_dim}, {d_dim}] copied verbatim");

    // ---- per-text processing → rows ----
    // row = (seq_row_src: student input id, tgt: sparse (sid,logp) or onehot)
    struct Row {
        in_tok: u32,
        soft: Option<Vec<(u32, f32)>>, // None → one-hot on tgt_tok
        tgt_tok: u32,
    }
    let mut rows: Vec<Row> = Vec::new();
    let mut n_aligned = 0usize;
    let mut n_soft = 0usize;
    let mut n_fallback = 0usize;
    let mut mass_in = 0f64;
    let mut mass_kept = 0f64;

    for t in &texts {
        let srows = match by_text.get(&t.id) {
            Some(r) => r,
            None => continue, // text had no scored positions
        };
        // teacher byte offsets: token k start → teacher pos k-1
        let tenc = match teacher_tok.encode(t.text.as_str(), false) {
            Ok(e) => e,
            Err(e) => {
                eprintln!("text {}: teacher encode failed: {e}", t.id);
                continue;
            }
        };
        let toffs = tenc.get_offsets();
        // map byte_start → teacher position index (pos predicting the
        // token that starts there). Token 0 has no predictor.
        let mut boundary: HashMap<usize, usize> = HashMap::new();
        for k in 1..toffs.len() {
            boundary.insert(toffs[k].0, k - 1);
        }
        // score rows indexed by teacher pos (dense 0..L-2)
        let mut score_at: HashMap<usize, usize> = HashMap::new();
        for &r in srows {
            score_at.insert(pos[r] as usize, r);
        }

        let senc = match student_tok.encode(t.text.as_str(), false) {
            Ok(e) => e,
            Err(e) => {
                eprintln!("text {}: student encode failed: {e}", t.id);
                continue;
            }
        };
        let sids: Vec<u32> = senc.get_ids().iter().map(|&x| x as u32).collect();
        let soffs = senc.get_offsets();
        if sids.len() < 2 || soffs.len() != sids.len() {
            continue;
        }

        for j in 0..sids.len() - 1 {
            let tgt_tok = sids[j + 1];
            let a = soffs[j + 1].0; // byte start of predicted token
            let mut soft: Option<Vec<(u32, f32)>> = None;
            if let Some(&tpos) = boundary.get(&a) {
                if let Some(&r) = score_at.get(&tpos) {
                    n_aligned += 1;
                    // probability mass per student id: teacher lp →
                    // p=exp(lp), summed over candidates mapping to sid.
                    let mut mass: HashMap<u32, f64> = HashMap::new();
                    let kk = k_dim.min(topk_cap);
                    for m in 0..kk {
                        let tid = topk_ids[r * k_dim + m] as u32;
                        let lp = topk_logp[r * k_dim + m] as f64;
                        mass_in += lp.exp();
                        if let Some(sid) = student_first_of_teacher(
                            tid,
                            &mut frag_cache,
                            &teacher_tok,
                            &student_tok,
                        ) {
                            if sid < student_vocab as u32 {
                                *mass.entry(sid).or_default() += lp.exp();
                                mass_kept += lp.exp();
                            }
                        }
                    }
                    if !mass.is_empty() {
                        let total: f64 = mass.values().sum();
                        let mut v: Vec<(u32, f32)> = mass
                            .iter()
                            .map(|(&sid, &m)| (sid, (m / total) as f32))
                            .collect();
                        // if teacher mass never landed on the true
                        // student token, reserve 2% so the hard signal
                        // isn't contradicted, renormalize the rest.
                        if !v.iter().any(|&(sid, _)| sid == tgt_tok) {
                            for x in v.iter_mut() {
                                x.1 *= 0.98;
                            }
                            v.push((tgt_tok, 0.02));
                        }
                        v.sort_unstable_by_key(|&(sid, _)| sid);
                        soft = Some(v);
                        n_soft += 1;
                    } else {
                        n_fallback += 1;
                    }
                }
            }
            rows.push(Row {
                in_tok: sids[j],
                soft,
                tgt_tok,
            });
        }
    }

    let n = rows.len();
    eprintln!(
        "rows: {n} | aligned positions: {n_aligned} | soft: {n_soft} | fallback: {n_fallback}"
    );
    eprintln!(
        "teacher mass captured: {:.3} (topk mass seen {:.1})",
        if mass_in > 0.0 { mass_kept / mass_in } else { 0.0 },
        mass_in
    );

    // --soft-first: stable-partition so every soft-target row precedes
    // every one-hot row. Campaign slices over the prefix then carry
    // pure teacher-distribution signal; the one-hot tail remains
    // available for later rounds or mix ratios.
    if soft_first {
        rows.sort_by_key(|r| r.soft.is_none() as usize);
        eprintln!("soft-first: {} soft rows lead, {} one-hot tail", n_soft, n - n_soft);
    }

    // ---- emit corpus safetensors: cemb, seq, tgts ----
    // Streaming write: header first (sizes known upfront), then each
    // tensor's bytes row-by-row. Peak memory stays ~rows + cemb +
    // one row buffer regardless of corpus size.
    let n = rows.len();
    let seq_bytes = n * d_dim * 4;
    let tgt_bytes = n * student_vocab * 4;
    let cemb_bytes_len = cemb_f32.len() * 4;
    let shape = |s: &[usize]| {
        s.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let header = format!(
        "{{\"cemb\":{{\"dtype\":\"F32\",\"shape\":[{}],\"data_offsets\":[0, {}]}},\
         \"seq\":{{\"dtype\":\"F32\",\"shape\":[{}, {}],\"data_offsets\":[{}, {}]}},\
         \"tgts\":{{\"dtype\":\"F32\",\"shape\":[{}, {}],\"data_offsets\":[{}, {}]}}}}",
        shape(&[v_dim, d_dim]),
        cemb_bytes_len,
        n,
        d_dim,
        cemb_bytes_len,
        cemb_bytes_len + seq_bytes,
        n,
        student_vocab,
        cemb_bytes_len + seq_bytes,
        cemb_bytes_len + seq_bytes + tgt_bytes,
    );
    let mut hbytes = header.into_bytes();
    while (8 + hbytes.len()) % 8 != 0 {
        hbytes.push(b' ');
    }
    let mut out = File::create(&out_path).unwrap_or_else(|e| panic!("create {out_path}: {e}"));
    out.write_all(&(hbytes.len() as u64).to_le_bytes()).unwrap();
    out.write_all(&hbytes).unwrap();

    // cemb verbatim (already f32 in memory)
    let cemb_raw: Vec<u8> = cemb_f32.iter().flat_map(|x| x.to_le_bytes()).collect();
    out.write_all(&cemb_raw).unwrap();

    // seq rows: cemb[in_tok]
    let mut rowbuf = vec![0f32; d_dim.max(student_vocab)];
    for row in &rows {
        let src = &cemb_f32[row.in_tok as usize * d_dim..row.in_tok as usize * d_dim + d_dim];
        rowbuf[..d_dim].copy_from_slice(src);
        let bytes: Vec<u8> = rowbuf[..d_dim].iter().flat_map(|x| x.to_le_bytes()).collect();
        out.write_all(&bytes).unwrap();
    }

    // tgts rows: soft probs or one-hot
    let mut trow = vec![0f32; student_vocab];
    for row in &rows {
        for x in trow.iter_mut() {
            *x = 0.0;
        }
        match &row.soft {
            Some(v) => {
                for &(sid, p) in v {
                    trow[sid as usize] = p;
                }
            }
            None => {
                trow[row.tgt_tok as usize] = 1.0;
            }
        }
        let bytes: Vec<u8> = trow.iter().flat_map(|x| x.to_le_bytes()).collect();
        out.write_all(&bytes).unwrap();
    }
    eprintln!("wrote {out_path} ({n} rows)");

    // ---- report ----
    let report = json!({
        "scores": scores_path,
        "texts": texts_path,
        "student_tokenizer": student_tok_path,
        "teacher_tokenizer": teacher_tok_path,
        "student_vocab": student_vocab,
        "cemb_from": cemb_from,
        "rows": n,
        "teacher_positions_aligned": n_aligned,
        "soft_rows": n_soft,
        "fallback_rows": n_fallback,
        "teacher_mass_in_topk": mass_in,
        "teacher_mass_mapped_to_student": mass_kept,
        "frag_cache_entries": frag_cache.len(),
        "soft_first": soft_first,
        "alignment_rule": "teacher boundary at student target start; teacher top-k fragment -> student first-token id; logsumexp",
    });
    if !report_path.is_empty() {
        std::fs::write(&report_path, serde_json::to_string_pretty(&report).unwrap())
            .unwrap_or_else(|e| panic!("report {report_path}: {e}"));
        eprintln!("wrote {report_path}");
    } else {
        eprintln!("{}", serde_json::to_string_pretty(&report).unwrap());
    }
}
