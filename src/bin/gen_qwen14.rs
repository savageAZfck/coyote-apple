// gen_qwen14 — emit the Qwen3-14B decode organism (.cy) for the Coyote ANE path (copy of gen_cy4b with 14B constants).
//
// Same contract as qwen28.cy: one `fn lN` ANE program per transformer
// layer (private instanced KV state per program), `fn head` for the
// logit head, `table emb` for the host-side embedding gather, and a
// host decode loop for standalone runs. The VM's step_decoder_token
// drives l0..l35 -> head directly when this file is loaded as a
// decoder organism.
//
// Weights bind frozen to a safetensors checkpoint. Layout notes
// verified against own4b_hf.rs and HF Qwen3:
//   q/k/v/o_proj rows/cols interleave head lo/hi halves:
//     head h half hf -> rows [h*128 + hf*64, +64)
//   gate/up_proj rows: FFN block b -> rows [b*FFN, +FFN)
//   down_proj cols:    FFN block b -> cols [b*FFN, +FFN)
//
//   coyote-apple-gen-cy4b --out cy4b.cy [--layers N] [--model FILE]
//       [--ffn-dim N] [--ffn-branches N] [--vocab N] [--attn-scale F]
//       [--joint-qk] [--rope-k] [--tie-lm] [--index index.json]
//       [--model-dir DIR]
//
// --qwen presets the Qwen3-4B spec (ffn=9728x1, V=151936,
// attn scale 1/sqrt(128), joint 128-dim QK-norm, RoPE on K, tied
// lm_head -> embed_tokens) for use with --index/--model-dir pointing
// at a HuggingFace checkpoint dir.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::PathBuf;

const L: usize = 40;
const D: usize = 5120;
const QH: usize = 40; // query heads
const KVH: usize = 8; // kv heads
const FHD: usize = 128; // full head dim (lo+hi)
const HD: usize = 64; // per-half head dim
const FD: usize = 17408; // per-branch ffn dim
const FB: usize = 1; // ffn branches
const V: usize = 151936;
const S: usize = 512; // kv horizon / seq len

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let get = |flag: &str| -> Option<String> {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let qwen = has("--qwen");
    let layers: usize = get("--layers")
        .and_then(|v| v.parse().ok())
        .unwrap_or(L)
        .min(L);
    // ANEC softmax sizes are {64,256,1024} — the trained 512-token
    // horizon must clamp to the largest legal window below it.
    let sq: usize = get("--seq")
        .and_then(|v| v.parse().ok())
        .unwrap_or(if qwen { 256 } else { S })
        .min(S);
    let ffd: usize = get("--ffn-dim")
        .and_then(|v| v.parse().ok())
        .unwrap_or(if qwen { 17408 } else { FD });
    let fbr: usize = get("--ffn-branches")
        .and_then(|v| v.parse().ok())
        .unwrap_or(if qwen { 1 } else { FB });
    let voc: usize = get("--vocab")
        .and_then(|v| v.parse().ok())
        .unwrap_or(if qwen { 151936 } else { V });
    let scale: f64 = get("--attn-scale")
        .and_then(|v| v.parse().ok())
        .unwrap_or(if qwen {
            0.08838834764831845 // 1/sqrt(128)
        } else {
            0.125 // 1/sqrt(64) — cy4b's trained convention
        });
    let joint_qk = has("--joint-qk") || qwen;
    let rope_k = has("--rope-k") || qwen;
    let tie_lm = has("--tie-lm"); // Qwen3-14B embeddings are untied
    // --q4 stores matmul weights as int8-blockwise + fp16 scales via
    // constexpr_blockwise_shift_scale (~half the shard bytes); norms,
    // states and the embedding table stay fp16.
    let pdt = if has("--q4") { "q4" } else { "f16" };
    // --train makes every param trainable (Qwen weights become the
    // init, not the owner — ckpt/grad mutate them under your corpus).
    let qual = if has("--train") { "trainable" } else { "frozen" };
    let model_dir = get("--model-dir").unwrap_or_else(|| {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        home.join("models/qwen3-14b-4bit-mlx").display().to_string()
    });
    // tensor name -> shard file, from a safetensors index.json. When
    // absent, every binding points at the single --model file.
    let shard_map: Option<HashMap<String, String>> = get("--index").map(|p| {
        let txt = std::fs::read_to_string(&p).expect("read index");
        let mut map = HashMap::new();
        // hand-rolled scan: "tensor.name": "model-0000X-of-0000Y.safetensors"
        let mut rest = txt.as_str();
        while let Some(i) = rest.find("\": \"") {
            let name_start = rest[..i].rfind('"').unwrap();
            let name = &rest[name_start + 1..i];
            let after = &rest[i + 4..];
            let end = after.find('"').unwrap();
            let file = &after[..end];
            if file.ends_with(".safetensors") {
                map.insert(name.to_string(), file.to_string());
            }
            rest = &after[end..];
        }
        map
    });
    // full "path::tensor" prefix for a HF tensor name
    let bind = |tensor: &str| -> String {
        match &shard_map {
            Some(map) => {
                let shard = map
                    .get(tensor)
                    .or_else(|| map.get(&format!("{tensor}.qweight")))
                    .unwrap_or_else(|| panic!("tensor {tensor} not in index"));
                format!("{model_dir}/{shard}::{tensor}")
            }
            None => {
                let m = get("--model").unwrap_or_else(|| {
                    let home =
                        std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
                    home.join("cy4b/cy4b_model/model.safetensors")
                        .display()
                        .to_string()
                });
                format!("{m}::{tensor}")
            }
        }
    };
    let out = get("--out").unwrap_or_else(|| "cy4b.cy".to_string());

    let mut o = String::new();
    macro_rules! w {
        ($($t:tt)*) => { let _ = writeln!(o, $($t)*); };
    }

    w!("// cy4b.cy — CY4B decode organism, generated by coyote-apple-gen-cy4b.");
    w!("// {layers} layer programs on the chip, each with its own instanced");
    w!("// KV cache; gather/dispatch/argmax live on the host. Weights are");
    w!("// frozen bindings into a safetensors checkpoint.");
    w!("//");
    w!("// spec: L={L} D={D} Q={QH} KV={KVH} ffn={fbr}x{ffd} V={voc} S={sq} scale={scale}");
    w!();

    // ---- params: lnf/lmh first (head), then per-layer blocks ----
    w!("param lnf: {qual} f16[{D}] @ \"{}\"", bind("model.norm.weight"));
    let lm_tensor = if tie_lm {
        "model.embed_tokens.weight"
    } else {
        "lm_head.weight"
    };
    w!(
        "param lmh: {qual} {pdt}[{D}, {voc}] @ \"{}\"",
        bind(lm_tensor)
    );
    w!();
    for l in 0..layers {
        let p = format!("model.layers.{l}");
        w!("param l{l}_ln1: {qual} f16[{D}] @ \"{}\"", bind(&format!("{p}.input_layernorm.weight")));
        w!("param l{l}_ln2: {qual} f16[{D}] @ \"{}\"", bind(&format!("{p}.post_attention_layernorm.weight")));
        if joint_qk {
            w!("param l{l}_qn: {qual} f16[{FHD}] @ \"{}\"", bind(&format!("{p}.self_attn.q_norm.weight")));
            w!("param l{l}_kn: {qual} f16[{FHD}] @ \"{}\"", bind(&format!("{p}.self_attn.k_norm.weight")));
        } else {
            w!("param l{l}_qnl: {qual} f16[{HD}] @ \"{}[0:{HD}]\"", bind(&format!("{p}.self_attn.q_norm.weight")));
            w!("param l{l}_qnh: {qual} f16[{HD}] @ \"{}[{HD}:{FHD}]\"", bind(&format!("{p}.self_attn.q_norm.weight")));
            w!("param l{l}_knl: {qual} f16[{HD}] @ \"{}[0:{HD}]\"", bind(&format!("{p}.self_attn.k_norm.weight")));
            w!("param l{l}_knh: {qual} f16[{HD}] @ \"{}[{HD}:{FHD}]\"", bind(&format!("{p}.self_attn.k_norm.weight")));
        }
        for h in 0..KVH {
            for (pr, hf) in [("k", 0usize), ("k", 1), ("v", 0), ("v", 1)] {
                let nm = if hf == 0 { "lo" } else { "hi" };
                let r0 = h * FHD + hf * HD;
                w!(
                    "param l{l}_{pr}{h}{nm}: {qual} {pdt}[{D}, {HD}] @ \"{}[{r0}:{r1}]\"",
                    bind(&format!("{p}.self_attn.{pr}_proj.weight")),
                    r1 = r0 + HD
                );
            }
        }
        for h in 0..QH {
            for hf in 0..2 {
                let nm = if hf == 0 { "lo" } else { "hi" };
                let r0 = h * FHD + hf * HD;
                w!(
                    "param l{l}_q{h}{nm}: {qual} {pdt}[{D}, {HD}] @ \"{}[{r0}:{r1}]\"",
                    bind(&format!("{p}.self_attn.q_proj.weight")),
                    r1 = r0 + HD
                );
                w!(
                    "param l{l}_o{h}{nm}: {qual} {pdt}[{HD}, {D}] @ \"{}[0:{D},{r0}:{r1}]\"",
                    bind(&format!("{p}.self_attn.o_proj.weight")),
                    r1 = r0 + HD
                );
            }
        }
        for b in 0..fbr {
            let f0 = b * ffd;
            w!("param l{l}_wg{b}: {qual} {pdt}[{D}, {ffd}] @ \"{}[{f0}:{}]\"", bind(&format!("{p}.mlp.gate_proj.weight")), f0 + ffd);
            w!("param l{l}_wu{b}: {qual} {pdt}[{D}, {ffd}] @ \"{}[{f0}:{}]\"", bind(&format!("{p}.mlp.up_proj.weight")), f0 + ffd);
            w!(
                "param l{l}_wd{b}: {qual} {pdt}[{ffd}, {D}] @ \"{}[0:{D},{f0}:{}]\"",
                bind(&format!("{p}.mlp.down_proj.weight")),
                f0 + ffd
            );
        }
        w!();
    }

    // ---- state: shared names, instanced per program ----
    w!("state kv {{");
    for h in 0..KVH {
        for pr in ["k", "v"] {
            for hf in ["lo", "hi"] {
                w!("    {pr}{h}{hf}: f16[{sq}, {HD}]");
            }
        }
    }
    w!("}}");
    w!();

    // ---- tables ----
    w!("table emb: f16[{voc}, {D}] @ \"{}\"", bind("model.embed_tokens.weight"));
    w!();

    // ---- layer fns ----
    let ratio = QH / KVH;
    for l in 0..layers {
        w!(
            "fn l{l}(x: f16[{D}], pos: f16[{sq}], mask: f16[{sq}], cos: f16[{HD}], sin: f16[{HD}]) -> f16[{D}] {{"
        );
        w!("    let h{l} = rmsnorm(x, l{l}_ln1);");
        for h in 0..QH {
            if joint_qk {
                w!("    let qn{h} = rmsnorm(concat(h{l} @ l{l}_q{h}lo, h{l} @ l{l}_q{h}hi), l{l}_qn);");
                w!("    let q{h}l = qn{h}[0..{HD}];");
                w!("    let q{h}h = qn{h}[{HD}..{FHD}];");
            } else {
                w!("    let q{h}l = rmsnorm(h{l} @ l{l}_q{h}lo, l{l}_qnl);");
                w!("    let q{h}h = rmsnorm(h{l} @ l{l}_q{h}hi, l{l}_qnh);");
            }
            w!("    let rq{h}l = q{h}l * cos - q{h}h * sin;");
            w!("    let rq{h}h = q{h}h * cos + q{h}l * sin;");
        }
        for h in 0..KVH {
            if joint_qk {
                w!("    let kn{h} = rmsnorm(concat(h{l} @ l{l}_k{h}lo, h{l} @ l{l}_k{h}hi), l{l}_kn);");
                w!("    let k{h}l = kn{h}[0..{HD}];");
                w!("    let k{h}h = kn{h}[{HD}..{FHD}];");
            } else {
                w!("    let k{h}l = rmsnorm(h{l} @ l{l}_k{h}lo, l{l}_knl);");
                w!("    let k{h}h = rmsnorm(h{l} @ l{l}_k{h}hi, l{l}_knh);");
            }
            w!("    let v{h}l = h{l} @ l{l}_v{h}lo;");
            w!("    let v{h}h = h{l} @ l{l}_v{h}hi;");
            if rope_k {
                w!("    let rk{h}l = k{h}l * cos - k{h}h * sin;");
                w!("    let rk{h}h = k{h}h * cos + k{h}l * sin;");
                w!("    kv.k{h}lo[pos] = rk{h}l;");
                w!("    kv.k{h}hi[pos] = rk{h}h;");
            } else {
                w!("    kv.k{h}lo[pos] = k{h}l;");
                w!("    kv.k{h}hi[pos] = k{h}h;");
            }
            w!("    kv.v{h}lo[pos] = v{h}l;");
            w!("    kv.v{h}hi[pos] = v{h}h;");
        }
        let mut att = String::new();
        for h in 0..QH {
            let kvh = h / ratio;
            w!(
                "    let s{h} = softmax((rq{h}l @ kv.k{kvh}lo.T + rq{h}h @ kv.k{kvh}hi.T) * {scale} + mask);"
            );
            w!("    let c{h}l = s{h} @ kv.v{kvh}lo;");
            w!("    let c{h}h = s{h} @ kv.v{kvh}hi;");
            w!("    let a{h} = c{h}l @ l{l}_o{h}lo + c{h}h @ l{l}_o{h}hi;");
            if h > 0 {
                att.push_str(" + ");
            }
            att.push_str(&format!("a{h}"));
        }
        w!("    let att{l} = {att};");
        w!("    let r{l} = x + att{l};");
        w!("    let n{l} = rmsnorm(r{l}, l{l}_ln2);");
        for b in 0..fbr {
            w!("    let f{l}_{b} = (silu(n{l} @ l{l}_wg{b}) * (n{l} @ l{l}_wu{b})) @ l{l}_wd{b};");
        }
        let fsum: Vec<String> = (0..fbr).map(|b| format!("f{l}_{b}")).collect();
        w!("    r{l} + {}", fsum.join(" + "));
        w!("}}");
        w!();
    }

    // ---- head ----
    w!("fn head(h: f16[{D}]) -> f16[{voc}] {{");
    w!("    rmsnorm(h, lnf) @ lmh");
    w!("}}");
    w!();

    // ---- host decode (standalone `coyote run`; VM step_decoder_token
    // drives l*/head directly for resident decode) ----
    w!("host fn main() -> i64 {{");
    w!("    let me = self_token();");
    w!("    witness(\"born\", me);");
    w!("    print(\"cy4b organism\", me.id);");
    w!("    var tok = 0;");
    w!("    var x = emb[tok];");
    w!("    var step = 0;");
    w!("    while step < 8 {{");
    w!("        let p = onehot(step % {sq}, {sq});");
    w!("        let m = causal(step % {sq}, {sq});");
    w!("        let c = rope_cos(step, {HD});");
    w!("        let s = rope_sin(step, {HD});");
    for l in 0..layers {
        w!("        x = l{l}(x, p, m, c, s);");
    }
    w!("        let lg = head(x);");
    w!("        tok = argmax(lg);");
    w!("        print(\"step\", step, \"tok\", tok);");
    w!("        witness(\"tok\", tok);");
    w!("        x = emb[tok];");
    w!("        step += 1;");
    w!("    }}");
    w!("    witness(\"done\", step);");
    w!("    return tok;");
    w!("}}");

    std::fs::write(&out, &o).expect("write output");
    eprintln!("wrote {out} ({} lines, {layers} layers)", o.lines().count());
}
