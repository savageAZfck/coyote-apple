//! pcc.rs — the `pcc fn` execution site: attested remote compute.
//!
//! Same wire as `mesh fn` (wire.rs) with the PCC posture layered on:
//!
//!   1. `attest` — before any program or tensor crosses, the client asks
//!      the node for its attestation manifest: {node, build, caps, nonce}
//!      plus an HMAC proof binding the nonce to the treaty secret. The
//!      client verifies the proof FIRST — verify-before-secrets — and
//!      only then binds the program.
//!   2. `bind` — program source upload, as mesh. The bind frame carries
//!      the engine tag (`plain` or `enc`) so a `pcc enc fn` node stages
//!      ciphertext evaluation.
//!   3. `exec` — inputs as f32 payload (plain) or length-prefixed ring-LWE
//!      CKKS ciphertexts plus the client's public evaluation key (enc). The
//!      client holds the CKKS secret and decrypts the result; the node
//!      evaluates in the ciphertext domain and never sees plaintext. Every
//!      `result` is signed:
//!      `text` = HMAC(secret, "pcc-result:{nonce}:{sha256(payload)}"),
//!      verified client-side before the data is trusted.
//!
//! This is the loopback attested pair — the manifest is software-grade
//! (same shape a real T2/PCC attestation plugs into: nonce-bound proof,
//! declared build, capability set). The seam is stable: swap
//! `attestation()` for a hardware quote and the language doesn't change.

use crate::enc_ckks;
use crate::wire;
use coyote::ast::IoDir;
use coyote::backend::{Backend, BackendEmit, BackendExec};
use coyote::typeck::{CTy, TProgram};
use sha2::{Digest, Sha256};
use std::net::TcpStream;
use std::path::Path;
use std::sync::Arc;

pub struct PccBackend;

fn sha256_hex(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn io_plan(
    tp: &TProgram,
) -> (
    Vec<(String, CTy, bool)>,
    Vec<(String, String, CTy, Option<String>)>,
    Vec<(String, String, CTy)>,
    Vec<(String, String, CTy)>,
    Vec<(String, String, CTy)>,
    (String, CTy),
) {
    let inputs: Vec<(String, CTy, bool)> = tp
        .ios
        .iter()
        .filter(|(_, d, _)| matches!(d, IoDir::In))
        .map(|(n, _, t)| (n.clone(), t.clone(), true))
        .collect();
    let trainable: Vec<(String, String, CTy, Option<String>)> = tp
        .params
        .iter()
        .map(|p| (p.name.clone(), p.name.clone(), p.ty.clone(), p.src.clone()))
        .collect();
    let states = tp.states.clone();
    let param_outs = trainable
        .iter()
        .map(|(n, p, t, _)| (n.clone(), p.clone(), t.clone()))
        .collect();
    let state_outs = states
        .iter()
        .map(|(_k, p, t)| (p.clone(), p.clone(), t.clone()))
        .collect();
    let output = ("out".to_string(), tp.ret.ty.clone());
    (inputs, trainable, states, param_outs, state_outs, output)
}

impl Backend for PccBackend {
    fn emit(
        &self,
        src: &str,
        name: &str,
        tp: &TProgram,
        dir: &Path,
    ) -> Result<BackendEmit, String> {
        let (inputs, trainable, states, param_outs, state_outs, output) = io_plan(tp);
        let engine = if tp.target == coyote::ast::Target::Enc {
            "enc"
        } else {
            "plain"
        };
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("program.cy"), src).map_err(|e| e.to_string())?;
        std::fs::write(
            dir.join("pcc_manifest.json"),
            serde_json::to_string_pretty(&serde_json::json!({
                "name": name,
                "site": "pcc",
                "engine": engine,
                "host": std::env::var("COYOTE_PCC_HOST")
                    .unwrap_or_else(|_| "127.0.0.1:9722".into()),
                "ins": inputs.iter().map(|(p, t, _)| serde_json::json!({
                    "port": p, "dims": t.dims,
                })).collect::<Vec<_>>(),
                "out": { "port": output.0, "dims": output.1.dims },
                "posture": "attest-first: verify-before-secrets; signed results",
                "wire": "badapple-mesh/1 + pcc/attest/1",
            }))
            .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        Ok(BackendEmit {
            inputs,
            trainable,
            states,
            param_outs,
            state_outs,
            output,
            note: "pcc attested dispatch".into(),
            opaque: Box::new(()),
        })
    }

    fn load(
        &self,
        _tp: &TProgram,
        name: &str,
        _emit: &BackendEmit,
        dir: &Path,
    ) -> Result<Box<dyn BackendExec>, String> {
        let manifest: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join("pcc_manifest.json"))
                .map_err(|e| format!("pcc manifest: {e}"))?,
        )
        .map_err(|e| format!("pcc manifest json: {e}"))?;
        let host = std::env::var("COYOTE_PCC_HOST").unwrap_or_else(|_| {
            manifest["host"]
                .as_str()
                .unwrap_or("127.0.0.1:9722")
                .to_string()
        });
        let engine = manifest["engine"].as_str().unwrap_or("plain").to_string();
        let src = std::fs::read_to_string(dir.join("program.cy"))
            .map_err(|e| format!("program source: {e}"))?;
        let secret = wire::resolve_secret()?;
        let enc = std::env::var("COYOTE_MESH_ENC").ok().as_deref() != Some("0");
        let (mut s, cipher) = wire::connect(&host, &secret, enc, 120)?;

        // 1. attest — verify the node BEFORE anything sensitive crosses.
        let mut at = wire::Frame::new("attest");
        at.prompt = Some(name.into());
        wire::write_packet(&mut s, &at, &[], cipher.as_ref())?;
        let (resp, _) = wire::read_packet(&mut s, cipher.as_ref())?;
        if resp.op == "error" {
            return Err(format!(
                "pcc attest refused: {}",
                resp.error.unwrap_or_default()
            ));
        }
        if resp.op != "attest-ok" {
            return Err(format!("pcc attest: expected attest-ok, got {}", resp.op));
        }
        let att: serde_json::Value = serde_json::from_str(resp.text.as_deref().unwrap_or("{}"))
            .map_err(|e| format!("attestation json: {e}"))?;
        let nonce = att["nonce"]
            .as_str()
            .ok_or_else(|| "attestation missing nonce".to_string())?
            .to_string();
        let class = att["attestation_class"].as_str().unwrap_or("unknown");
        let allow_software =
            std::env::var("COYOTE_PCC_ALLOW_SOFTWARE_ATTEST").ok().as_deref() == Some("1");
        let claim = att["node"].as_str().unwrap_or("unknown");
        if class == "secure-enclave-p256" {
            let msg = format!("pcc-attest:{nonce}");
            let pubkey = att["public_key"]
                .as_str()
                .ok_or_else(|| "attestation missing public_key".to_string())?;
            let sig = att["sig"]
                .as_str()
                .ok_or_else(|| "attestation missing sig".to_string())?;
            let expect_mac = wire::hmac_hex(&secret, &msg);
            if att["channel_mac"].as_str().unwrap_or("") != expect_mac
                || att["message"].as_str().unwrap_or("") != msg
            {
                return Err("pcc attestation channel mac invalid — refusing to bind".into());
            }
            let (ok, out_s, _) = se_helper_run(&["verify", &msg, pubkey, sig])?;
            if !ok {
                return Err(format!(
                    "pcc Secure Enclave attestation invalid — refusing to bind ({})",
                    out_s.trim()
                ));
            }
            if let Ok(pin) = std::env::var("COYOTE_PCC_SE_FINGERPRINT") {
                let pin = pin.trim();
                if !pin.is_empty() && att["key_fingerprint"].as_str() != Some(pin) {
                    return Err(
                        "pcc Secure Enclave fingerprint does not match pinned COYOTE_PCC_SE_FINGERPRINT"
                            .into(),
                    );
                }
            }
            eprintln!(
                "pcc: attested {claim} caps={} attestation=secure-enclave-p256 fingerprint={} nonce={}…",
                att["caps"].as_str().unwrap_or("-"),
                att["key_fingerprint"].as_str().unwrap_or("-"),
                &nonce[..16.min(nonce.len())]
            );
        } else if class == "software-loopback" {
            if !allow_software {
                return Err(
                    "pcc attestation is software-loopback, not Secure Enclave — refusing to bind"
                        .into(),
                );
            }
            let sig = att["sig"].as_str().unwrap_or("");
            let expect = wire::hmac_hex(&secret, &format!("pcc-attest:{nonce}"));
            if sig != expect {
                return Err("pcc attestation invalid — refusing to bind".into());
            }
            eprintln!(
                "pcc: attested {claim} caps={} attestation=software-loopback nonce={}…",
                att["caps"].as_str().unwrap_or("-"),
                &nonce[..16.min(nonce.len())]
            );
        } else {
            return Err(format!("pcc attestation class {class} unsupported — refusing to bind"));
        }


        // 2. bind — now secrets may cross.
        let mut bind = wire::Frame::new("bind");
        bind.prompt = Some(name.into());
        bind.text = Some(engine.clone());
        bind.shape = Some(vec![src.len()]);
        bind.dtype = Some("uint8".into());
        wire::write_packet(&mut s, &bind, src.as_bytes(), cipher.as_ref())?;
        let (resp, _) = wire::read_packet(&mut s, cipher.as_ref())?;
        match resp.op.as_str() {
            "bind-ok" | "result" => {}
            "error" => {
                return Err(format!(
                    "pcc bind rejected: {}",
                    resp.error.unwrap_or_default()
                ))
            }
            other => return Err(format!("pcc bind: expected bind-ok, got {other}")),
        }

        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x5eed);
        Ok(Box::new(PccExec {
            stream: s,
            cipher,
            engine,
            nonce,
            secret,
            ins: manifest["ins"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| Some(v["port"].as_str()?.to_string()))
                        .collect()
                })
                .unwrap_or_default(),
            remote_wit: std::collections::VecDeque::new(),
            ckks_key: enc_ckks::CkksKey::new(seed),
            ckks_rng: seed ^ 0x9e37_79b9_7f4a_7c15,
        }))
    }
}

struct PccExec {
    stream: TcpStream,
    cipher: Option<wire::SessionCipher>,
    engine: String,
    nonce: String,
    secret: Vec<u8>,
    ins: Vec<String>,
    remote_wit: std::collections::VecDeque<(String, String)>,
    ckks_key: enc_ckks::CkksKey,
    ckks_rng: u64,
}

impl PccExec {
    fn verify_result(&self, resp: &wire::Frame, payload: &[u8]) -> Result<(), String> {
        let sig = resp
            .text
            .as_deref()
            .ok_or_else(|| "pcc result unsigned".to_string())?;
        let expect = wire::hmac_hex(
            &self.secret,
            &format!("pcc-result:{}:{}", self.nonce, sha256_hex(payload)),
        );
        if sig != expect {
            return Err("pcc result signature invalid".into());
        }
        Ok(())
    }

    fn run_plain(&mut self, writes: &[(String, Vec<f32>)]) -> Result<Vec<f32>, String> {
        let mut f = wire::Frame::new("exec");
        let total: usize = writes.iter().map(|(_, d)| d.len()).sum();
        f.shape = Some(vec![total]);
        f.dtype = Some("float32".into());
        let mut payload = Vec::new();
        for port in &self.ins {
            let data = writes
                .iter()
                .find(|(w, _)| w == port)
                .map(|(_, d)| d.clone())
                .unwrap_or_default();
            for v in data {
                payload.extend_from_slice(&v.to_le_bytes());
            }
        }
        wire::write_packet(&mut self.stream, &f, &payload, self.cipher.as_ref())?;
        let (resp, payload) = wire::read_packet(&mut self.stream, self.cipher.as_ref())?;
        if resp.op == "error" {
            return Err(format!("pcc exec: {}", resp.error.unwrap_or_default()));
        }
        self.verify_result(&resp, &payload)?;
        if let Some(w) = resp.witness {
            self.remote_wit.extend(w);
        }
        Ok(payload
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect())
    }

    /// enc×pcc — client encrypts with CKKS slots, sends the public
    /// evaluation key plus length-prefixed ciphertexts, and decrypts the
    /// length-prefixed ciphertext results. The node never sees the secret.
    fn run_enc(&mut self, writes: &[(String, Vec<f32>)]) -> Result<Vec<f32>, String> {
        let mut payload = Vec::new();
        let mut lanes = 0usize;
        let eval_bytes = enc_ckks::serialize_eval_key(&self.ckks_key.eval);
        payload.extend_from_slice(&(eval_bytes.len() as u32).to_le_bytes());
        payload.extend_from_slice(&eval_bytes);
        for port in &self.ins {
            let data = writes
                .iter()
                .find(|(w, _)| w == port)
                .map(|(_, d)| d.clone())
                .unwrap_or_default();
            for m in &data {
                let c = enc_ckks::encrypt_scalar(&self.ckks_key, *m as f64, &mut self.ckks_rng);
                let bytes = enc_ckks::serialize_ct(&c);
                payload.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                payload.extend_from_slice(&bytes);
                lanes += 1;
            }
        }
        let mut f = wire::Frame::new("exec");
        f.text = Some("enc".into());
        f.shape = Some(vec![lanes]);
        f.dtype = Some("ckks-ringlwe".into());
        wire::write_packet(&mut self.stream, &f, &payload, self.cipher.as_ref())?;
        let (resp, payload) = wire::read_packet(&mut self.stream, self.cipher.as_ref())?;
        if resp.op == "error" {
            return Err(format!("pcc exec: {}", resp.error.unwrap_or_default()));
        }
        self.verify_result(&resp, &payload)?;
        if let Some(w) = resp.witness {
            self.remote_wit.extend(w);
        }
        let mut out = Vec::new();
        let mut pos = 0usize;
        while pos < payload.len() {
            if pos + 4 > payload.len() {
                return Err("pcc enc result: truncated ciphertext length".into());
            }
            let len = u32::from_le_bytes(payload[pos..pos + 4].try_into().unwrap()) as usize;
            pos += 4;
            if pos + len > payload.len() {
                return Err("pcc enc result: truncated ciphertext body".into());
            }
            let start = pos;
            let ct = enc_ckks::deserialize_ct(&payload[..pos + len], &mut pos)
                .map_err(|e| format!("pcc enc result: {e}"))?;
            if pos != start + len {
                return Err("pcc enc result: ciphertext length mismatch".into());
            }
            out.push(enc_ckks::decrypt_scalar(&self.ckks_key, &ct)? as f32);
        }
        Ok(out)
    }
}

impl BackendExec for PccExec {
    fn run(&mut self, writes: &[(String, Vec<f32>)]) -> Result<Vec<f32>, String> {
        if self.engine == "enc" {
            self.run_enc(writes)
        } else {
            self.run_plain(writes)
        }
    }

    fn drain_remote(&mut self) -> Vec<(String, String)> {
        self.remote_wit.drain(..).collect()
    }
}

// ---------------------------------------------------------------------------
// pccnode — the attested end of the pair. Serves attest/bind/exec; for
// bound enc programs the exec payload is length-prefixed CKKS ciphertexts
// plus the public evaluation key, and the node evaluates
// in the ciphertext domain.
// ---------------------------------------------------------------------------

struct BoundProgram {
    name: String,
    engine: String,
    tp: TProgram,
    seq: u64,
}

fn se_helper_path() -> Option<String> {
    if let Ok(p) = std::env::var("NOMAD_SE_HELPER") {
        if !p.trim().is_empty() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join("nomad-se");
            if p.exists() {
                return Some(p.to_string_lossy().to_string());
            }
        }
    }
    None
}

fn se_helper_run(args: &[&str]) -> Result<(bool, String, String), String> {
    let helper = se_helper_path().ok_or_else(|| {
        "Secure Enclave helper nomad-se not found (set NOMAD_SE_HELPER)".to_string()
    })?;
    let out = std::process::Command::new(&helper)
        .args(args)
        .output()
        .map_err(|e| format!("run Secure Enclave helper {helper}: {e}"))?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    ))
}

fn software_attestation(nonce: &str, secret: &[u8]) -> serde_json::Value {
    serde_json::json!({
        "node": format!("coyote-apple/pccnode {}", env!("CARGO_PKG_VERSION")),
        "build": env!("CARGO_PKG_VERSION"),
        "caps": "plain,enc,cpu-eval",
        "attestation_class": "software-loopback",
        "nonce": nonce,
        "sig": wire::hmac_hex(secret, &format!("pcc-attest:{nonce}")),
    })
}

fn attestation(nonce: &str, secret: &[u8]) -> Result<serde_json::Value, String> {
    let message = format!("pcc-attest:{nonce}");
    let allow_software =
        std::env::var("COYOTE_PCC_ALLOW_SOFTWARE_ATTEST").ok().as_deref() == Some("1");
    match se_helper_run(&["attest", &message]) {
        Ok((true, stdout, _)) => {
            let mut v: serde_json::Value = serde_json::from_str(stdout.trim())
                .map_err(|e| format!("secure enclave attestation json: {e}"))?;
            if v["attestation_class"].as_str() != Some("secure-enclave-p256") {
                return Err("secure enclave helper returned wrong attestation class".into());
            }
            if v["sig"].as_str().unwrap_or("").is_empty()
                || v["public_key"].as_str().unwrap_or("").is_empty()
            {
                return Err("secure enclave attestation missing sig or public_key".into());
            }
            v["nonce"] = serde_json::json!(nonce);
            v["node"] =
                serde_json::json!(format!("coyote-apple/pccnode {}", env!("CARGO_PKG_VERSION")));
            v["build"] = serde_json::json!(env!("CARGO_PKG_VERSION"));
            v["caps"] = serde_json::json!("plain,enc,cpu-eval");
            v["message"] = serde_json::json!(message);
            v["channel_mac"] = serde_json::json!(wire::hmac_hex(secret, &message));
            Ok(v)
        }
        Ok((_, _, stderr)) => {
            if allow_software {
                Ok(software_attestation(nonce, secret))
            } else {
                Err(format!(
                    "Secure Enclave attestation failed: {}",
                    stderr.trim()
                ))
            }
        }
        Err(e) => {
            if allow_software {
                Ok(software_attestation(nonce, secret))
            } else {
                Err(e)
            }
        }
    }
}

/// `coyote-apple pccnode --listen host:port`
pub fn serve(listen: &str) -> Result<(), String> {
    let secret = wire::resolve_secret()?;
    let enc = std::env::var("COYOTE_MESH_ENC").ok().as_deref() != Some("0");
    let listener =
        std::net::TcpListener::bind(listen).map_err(|e| format!("bind {listen}: {e}"))?;
    println!("pccnode listening on {listen} (enc={enc})");
    for conn in listener.incoming() {
        let mut s = match conn {
            Ok(s) => s,
            Err(e) => {
                eprintln!("accept: {e}");
                continue;
            }
        };
        let secret = secret.clone();
        std::thread::spawn(move || {
            if let Err(e) = serve_conn(&mut s, &secret, enc) {
                let mut f = wire::Frame::new("error");
                f.error = Some(e);
                let _ = wire::write_frame(&mut s, &f);
            }
        });
    }
    Ok(())
}

fn sign_result(nonce: &str, secret: &[u8], payload: &[u8]) -> String {
    wire::hmac_hex(
        secret,
        &format!("pcc-result:{}:{}", nonce, sha256_hex(payload)),
    )
}

fn serve_conn(s: &mut TcpStream, secret: &[u8], enc: bool) -> Result<(), String> {
    let nonce = wire::server_handshake(s, secret)?;
    let cipher = enc.then(|| wire::SessionCipher::new(secret));
    let mut progs: Vec<BoundProgram> = Vec::new();
    loop {
        let (frame, payload) = match wire::read_packet(s, cipher.as_ref()) {
            Ok(v) => v,
            Err(_) => return Ok(()),
        };
        match frame.op.as_str() {
            "attest" => {
                let mut r = wire::Frame::new("attest-ok");
                let att = attestation(&nonce, secret)?;
                r.text = Some(att.to_string());
                wire::write_packet(s, &r, &[], cipher.as_ref())?;
            }
            "ping" => {
                let mut r = wire::Frame::new("result");
                r.token = Some(progs.len() as i64);
                wire::write_packet(s, &r, &[], cipher.as_ref())?;
            }
            "bind" => {
                let fname = frame.prompt.clone().unwrap_or_default();
                let engine = frame.text.clone().unwrap_or_else(|| "plain".into());
                let src = String::from_utf8(payload)
                    .map_err(|e| format!("bind payload not utf8: {e}"))?;
                let ast = coyote::parser::parse(&src).map_err(|d| d.to_string())?;
                let checked = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
                let tp = checked
                    .ane
                    .into_iter()
                    .find(|(n, _)| n == &fname)
                    .map(|(_, t)| t)
                    .ok_or_else(|| format!("no fn `{fname}` in bound source"))?;
                progs.push(BoundProgram {
                    name: fname,
                    engine,
                    tp,
                    seq: 0,
                });
                let mut r = wire::Frame::new("bind-ok");
                r.token = Some((progs.len() - 1) as i64);
                wire::write_packet(s, &r, &[], cipher.as_ref())?;
            }
            "exec" | "step" => {
                let prog = progs
                    .last_mut()
                    .ok_or_else(|| "exec before bind".to_string())?;
                prog.seq += 1;
                let (payload_out, tag) =
                    if prog.engine == "enc"
                        || frame.dtype.as_deref() == Some("ckks-ringlwe")
                    {
                        exec_ciphertext(prog, &payload)?
                    } else {
                        exec_plain(prog, &payload)?
                    };
                let mut r = wire::Frame::new("result");
                r.text = Some(sign_result(&nonce, secret, &payload_out));
                r.witness = Some(vec![
                    ("pcc-exec".into(), tag),
                    ("pcc-node".into(), format!("{}#{}", prog.name, prog.seq)),
                ]);
                wire::write_packet(s, &r, &payload_out, cipher.as_ref())?;
            }
            "reset" => {
                progs.clear();
                let r = wire::Frame::new("result");
                wire::write_packet(s, &r, &[], cipher.as_ref())?;
            }
            other => {
                let mut r = wire::Frame::new("error");
                r.error = Some(format!("unknown op {other}"));
                wire::write_packet(s, &r, &[], cipher.as_ref())?;
            }
        }
    }
}

/// f32 in → f32 out through the resident evaluator.
fn exec_plain(prog: &mut BoundProgram, payload: &[u8]) -> Result<(Vec<u8>, String), String> {
    let mut ins: std::collections::HashMap<String, Vec<f32>> = std::collections::HashMap::new();
    let mut off = 0usize;
    for (pname, dir, ty) in prog.tp.ios.iter() {
        if !matches!(dir, IoDir::In) {
            continue;
        }
        let elems: usize = ty.dims.iter().map(|d| (*d).max(0) as usize).product();
        let end = (off + elems * 4).min(payload.len());
        let mut v = Vec::with_capacity(elems);
        for c in payload[off..end].chunks_exact(4) {
            v.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
        }
        ins.insert(pname.clone(), v);
        off = end;
    }
    let mut ev = coyote::eval::Evaluator::new(&prog.tp);
    let out = ev
        .run(&ins)
        .map_err(|d| format!("node eval ({}): {d}", prog.name))?;
    let mut payload_out = Vec::with_capacity(out.len() * 4);
    for v in &out {
        payload_out.extend_from_slice(&v.to_le_bytes());
    }
    Ok((payload_out, "plain".into()))
}

/// Ring-LWE CKKS ciphertexts in → ciphertexts out — the node never holds
/// the secret. Payload: `[eval_key_len u32][eval_key][ct_len u32][ct]...`.
fn exec_ciphertext(prog: &mut BoundProgram, payload: &[u8]) -> Result<(Vec<u8>, String), String> {
    let mut pos = 0usize;
    if pos + 4 > payload.len() {
        return Err("pcc enc: truncated evaluation-key length".into());
    }
    let eval_len = u32::from_le_bytes(payload[pos..pos + 4].try_into().unwrap()) as usize;
    pos += 4;
    if pos + eval_len > payload.len() {
        return Err("pcc enc: truncated evaluation key".into());
    }
    let mut epos = pos;
    let eval = enc_ckks::deserialize_eval_key(&payload[..pos + eval_len], &mut epos)
        .map_err(|e| format!("pcc enc eval key: {e}"))?;
    if epos != pos + eval_len {
        return Err("pcc enc: evaluation-key length mismatch".into());
    }
    pos += eval_len;
    let mut ct_ins: Vec<(String, Vec<enc_ckks::Ct>)> = Vec::new();
    for (pname, dir, ty) in prog.tp.ios.iter() {
        if !matches!(dir, IoDir::In) {
            continue;
        }
        let lanes: usize = ty.dims.iter().map(|d| (*d).max(0) as usize).product();
        let mut cts = Vec::with_capacity(lanes);
        for _ in 0..lanes {
            if pos + 4 > payload.len() {
                return Err("pcc enc: truncated ciphertext length".into());
            }
            let len = u32::from_le_bytes(payload[pos..pos + 4].try_into().unwrap()) as usize;
            pos += 4;
            if pos + len > payload.len() {
                return Err("pcc enc: truncated ciphertext body".into());
            }
            let start = pos;
            let ct = enc_ckks::deserialize_ct(&payload[..pos + len], &mut pos)
                .map_err(|e| format!("pcc enc ciphertext: {e}"))?;
            if pos != start + len {
                return Err("pcc enc: ciphertext length mismatch".into());
            }
            cts.push(ct);
        }
        ct_ins.push((pname.clone(), cts));
    }
    if pos != payload.len() {
        return Err("pcc enc: trailing input bytes".into());
    }
    // node params stay plaintext — CHET posture: weights are the node's,
    // the data is the client's, encrypted end to end.
    let pt: Vec<(String, Vec<f64>)> = prog
        .tp
        .params
        .iter()
        .map(|p| (p.name.clone(), vec![0.0; p.ty.numel() as usize]))
        .collect();
    let out = enc_ckks::run_ciphertext_with_key(&prog.tp, &ct_ins, &pt, &eval)?;
    let mut payload_out = Vec::new();
    for c in &out {
        let bytes = enc_ckks::serialize_ct(c);
        payload_out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        payload_out.extend_from_slice(&bytes);
    }
    Ok((payload_out, "enc".into()))
}

pub fn register() {
    coyote::backend::register_site(coyote::ast::Site::Pcc, Arc::new(PccBackend));
}
