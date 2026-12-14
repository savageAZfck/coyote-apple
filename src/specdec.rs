//! `coyote-apple specdec` — speculative decoding over resident shards.
//!
//! A draft `Decoder` (ANE-resident pipeline) proposes K tokens; the target
//! `Decoder` verifies them against its own greedy predictions. Accepted
//! tokens advance both decoders monotonically; on the first mismatch the
//! draft decoder `rewind`s its KV frontier to the mismatch position and
//! consumes the target's correcting token. Greedy verification is lossless
//! by construction: the emitted sequence is exactly the target model's
//! greedy sequence, which the verb proves in-process by regenerating with
//! plain `generate` and comparing token-for-token.
//!
//! Every round is tape-logged (JSONL: draft block, accepted count,
//! correction/bonus token), so a generation can be replayed and audited
//! from prompt + seed token ids + tape alone.
//!
//! Usage:
//!   coyote-apple specdec --draft <dir> --target <dir> --ids "1,2,3"
//!                        [--max-new N] [--draft-k K] [--tape file.jsonl]
//!                        [--draft-device ane|gpu|cpu|auto]
//!                        [--target-device ane|gpu|cpu|auto]

use mil_infer::ane_decode::Decoder;
use mil_infer::e5rt::DeviceMask;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

fn mask(s: &str) -> Result<DeviceMask, String> {
    match s {
        "ane" => Ok(DeviceMask::Ane),
        "gpu" => Ok(DeviceMask::Gpu),
        "cpu" => Ok(DeviceMask::Cpu),
        "auto" => Ok(DeviceMask::Auto),
        _ => Err(format!("unknown device {s} (ane|gpu|cpu|auto)")),
    }
}

fn arg<'a>(args: &'a [String], name: &str) -> Result<&'a str, String> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].as_str())
        .ok_or_else(|| format!("missing {name}"))
}

fn pred(x: Option<u32>) -> Result<u32, String> {
    x.ok_or_else(|| "decoder produced no prediction".to_string())
}

fn go(args: &[String]) -> Result<(), String> {
    let draft_dir = arg(args, "--draft")?;
    let target_dir = arg(args, "--target")?;
    let ids_s = arg(args, "--ids")?;
    let max_new: usize = args
        .windows(2)
        .find(|w| w[0] == "--max-new")
        .map(|w| w[1].parse().map_err(|_| "bad --max-new".to_string()))
        .transpose()?
        .unwrap_or(32);
    let draft_k: usize = args
        .windows(2)
        .find(|w| w[0] == "--draft-k")
        .map(|w| w[1].parse().map_err(|_| "bad --draft-k".to_string()))
        .transpose()?
        .unwrap_or(4);
    let tape_path = args
        .windows(2)
        .find(|w| w[0] == "--tape")
        .map(|w| w[1].clone());
    let dmask = mask(
        args.windows(2)
            .find(|w| w[0] == "--draft-device")
            .map(|w| w[1].as_str())
            .unwrap_or("ane"),
    )?;
    let tmask = mask(
        args.windows(2)
            .find(|w| w[0] == "--target-device")
            .map(|w| w[1].as_str())
            .unwrap_or("ane"),
    )?;
    let prompt: Vec<u32> = ids_s
        .split(',')
        .map(|s| s.trim().parse::<u32>().map_err(|_| format!("bad token id: {s}")))
        .collect::<Result<Vec<u32>, String>>()?;
    if prompt.is_empty() || max_new == 0 || draft_k == 0 {
        return Err("usage: specdec --draft DIR --target DIR --ids \"1,2,...\" [--max-new N] [--draft-k K] [--tape FILE]".into());
    }

    let t_open = Instant::now();
    let mut draft = Decoder::open_dir(Path::new(draft_dir), dmask).map_err(|e| format!("draft open: {e}"))?;
    let mut target = Decoder::open_dir(Path::new(target_dir), tmask).map_err(|e| format!("target open: {e}"))?;
    eprintln!("open draft+target: {:?}", t_open.elapsed());

    // Prefill both with the prompt. Invariant afterwards: both decoders
    // have consumed exactly `prompt`; `expected` is the target prediction
    // and `draft_next` the draft prediction for the next position.
    let (mut expected, mut draft_next) = {
        let mut e = 0u32;
        let mut d = 0u32;
        for &t in &prompt[..prompt.len() - 1] {
            target.push(t, false).map_err(|e| format!("target prefill: {e}"))?;
            draft.push(t, false).map_err(|e| format!("draft prefill: {e}"))?;
        }
        let last = *prompt.last().unwrap();
        e = pred(target.push(last, true).map_err(|e| format!("target prefill: {e}"))?)?;
        d = pred(draft.push(last, true).map_err(|e| format!("draft prefill: {e}"))?)?;
        (e, d)
    };

    let mut tape: Vec<String> = Vec::new();
    let mut out: Vec<u32> = Vec::new();
    let mut accepted_total: usize = 0;
    let mut drafted_total: usize = 0;
    let mut rounds: usize = 0;
    let t_spec = Instant::now();

    'outer: while out.len() < max_new {
        let base_pos = draft.position(); // tokens consumed by draft == committed prefix length
        let k = draft_k.min(max_new - out.len()).max(1);
        // Draft k greedy tokens (draft_next is already the first).
        let mut drafts: Vec<u32> = vec![draft_next];
        for _ in 1..k {
            let nx = pred(draft.push(*drafts.last().unwrap(), true).map_err(|e| format!("draft: {e}"))?)?;
            drafts.push(nx);
        }
        drafted_total += drafts.len();
        // Verify against target predictions.
        let mut acc = 0usize;
        while acc < drafts.len() {
            if drafts[acc] != expected {
                break;
            }
            out.push(drafts[acc]);
            acc += 1;
            accepted_total += 1;
            if out.len() >= max_new {
                break;
            }
            expected = pred(
                target
                    .push(drafts[acc - 1], true)
                    .map_err(|e| format!("target verify: {e}"))?,
            )?;
        }
        let mut corrected: Option<u32> = None;
        let mut bonus: Option<u32> = None;
        if out.len() < max_new {
            if acc < drafts.len() {
                // Mismatch: the target's prediction is the correct token.
                let correct = expected;
                corrected = Some(correct);
                out.push(correct);
                expected = pred(
                    target.push(correct, true).map_err(|e| format!("target correct: {e}"))?,
                )?;
                draft.rewind(base_pos + acc).map_err(|e| format!("draft rewind: {e}"))?;
                draft_next = pred(draft.push(correct, true).map_err(|e| format!("draft resync: {e}"))?)?;
            } else {
                // All drafted tokens accepted: `expected` is the bonus token.
                let b = expected;
                bonus = Some(b);
                out.push(b);
                if out.len() < max_new {
                    expected = pred(
                        target.push(b, true).map_err(|e| format!("target bonus: {e}"))?,
                    )?;
                    draft.push(drafts[drafts.len() - 1], false).map_err(|e| format!("draft sync: {e}"))?;
                    draft_next = pred(draft.push(b, true).map_err(|e| format!("draft resync: {e}"))?)?;
                }
            }
        }
        let num = |o: Option<u32>| o.map(|v| v.to_string()).unwrap_or_else(|| "null".to_string());
        tape.push(format!(
            "{{\"round\":{},\"draft\":[{}],\"accepted\":{},\"corrected\":{},\"bonus\":{}}}",
            rounds,
            drafts.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(","),
            acc,
            num(corrected),
            num(bonus)
        ));
        rounds += 1;
        if out.len() >= max_new {
            break 'outer;
        }
    }
    let spec_elapsed = t_spec.elapsed();
    out.truncate(max_new);

    // Lossless proof: plain greedy generation from the target must match.
    target.reset().map_err(|e| format!("target reset: {e}"))?;
    let t_plain = Instant::now();
    let plain = target
        .generate(&prompt, max_new)
        .map_err(|e| format!("plain generate: {e}"))?;
    let plain_elapsed = t_plain.elapsed();
    let lossless = plain == out;
    let alpha = if drafted_total > 0 {
        accepted_total as f64 / drafted_total as f64
    } else {
        0.0
    };
    let speedup = if spec_elapsed.as_secs_f64() > 0.0 {
        plain_elapsed.as_secs_f64() / spec_elapsed.as_secs_f64()
    } else {
        0.0
    };

    eprintln!(
        "specdec: {} tokens, {} rounds, accepted {}/{} (alpha={:.3}), spec {:?}, plain {:?}, speedup {:.2}x, lossless={}",
        out.len(),
        rounds,
        accepted_total,
        drafted_total,
        alpha,
        spec_elapsed,
        plain_elapsed,
        speedup,
        lossless
    );
    println!(
        "{}",
        out.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(",")
    );
    if let Some(path) = &tape_path {
        let mut body = tape.join("\n");
        body.push_str(&format!(
            "\n{{\"final\":true,\"tokens\":[{}],\"alpha\":{:.4},\"rounds\":{},\"lossless\":{},\"speedup\":{:.3}}}",
            out.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(","),
            alpha,
            rounds,
            lossless,
            speedup
        ));
        body.push('\n');
        std::fs::write(path, body).map_err(|e| format!("tape write: {e}"))?;
        eprintln!("tape: {path}");
    }
    if !lossless {
        return Err("LOSSLESS CHECK FAILED: speculative output != plain target greedy".into());
    }
    Ok(())
}

pub fn run(args: &[String]) -> Result<(), i32> {
    match go(args) {
        Ok(()) => Ok(()),
        Err(e) => {
            eprintln!("specdec: {e}");
            Err(1)
        }
    }
}
