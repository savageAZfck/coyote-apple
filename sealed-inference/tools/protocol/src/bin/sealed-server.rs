// sealed-server — model owner / garbler for proof-carrying private inference.
//
// Protocol v2: fresh garbling, fresh OT reply randomness and fresh nonces per
// session; frames carry magic + version + tag + length and are validated
// before allocation. The server can serve a batch of sequential sessions
// (--max-sessions N), generates an ephemeral Ed25519 key when asked, and
// survives malformed client sessions without stopping the accept loop.
use sealed_inference::*;
use std::collections::HashMap;
use std::io::Write;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn usage(code: i32) -> ! {
    eprintln!("usage: sealed-server keygen --key K --pubkey P");
    eprintln!("       sealed-server serve --listen 127.0.0.1:PORT --netlist N --model M \\");
    eprintln!("         (--key K | --ephemeral-key [--pubkey P]) --outdir D \\");
    eprintln!("         [--max-sessions N] [--idle-ms M] [--tamper-table] [--tamper-ot] [--seed HEX]");
    std::process::exit(code);
}

fn parse_args() -> (String, HashMap<String, String>) {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage(2);
    }
    if args[1] == "--help" || args[1] == "-h" || args[1] == "help" {
        usage(0);
    }
    let cmd = args[1].clone();
    let mut m = HashMap::new();
    let mut i = 2;
    while i < args.len() {
        let a = &args[i];
        if a == "--help" || a == "-h" {
            usage(0);
        }
        if a.starts_with("--") {
            if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                m.insert(a[2..].to_string(), args[i + 1].clone());
                i += 2;
            } else {
                m.insert(a[2..].to_string(), "1".to_string());
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    (cmd, m)
}

fn fail(msg: impl std::fmt::Display) -> ! {
    eprintln!("sealed-server: FAIL: {msg}");
    std::process::exit(1);
}

fn flag(args: &HashMap<String, String>, name: &str) -> bool {
    matches!(args.get(name).map(|s| s.as_str()), Some("1") | Some("true"))
}

fn atomic_write(path: &Path, data: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    std::fs::write(&tmp, data).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("rename {}: {e}", path.display()))
}

fn main() {
    let (cmd, args) = parse_args();
    match cmd.as_str() {
        "keygen" => keygen_cmd(&args),
        "serve" => serve_cmd(&args),
        _ => fail("unknown command (try --help)"),
    }
}

fn keygen_cmd(args: &HashMap<String, String>) {
    let key_path = args
        .get("key")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("artifacts/server.key"));
    let pub_path = args
        .get("pubkey")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("artifacts/server.pub"));
    let mut rng = Rng::os().unwrap_or_else(|e| fail(&e));
    let (sk, vk) = keygen(&mut rng).unwrap_or_else(|e| fail(&e));
    atomic_write(&key_path, format!("{}\n", hex(&sk.to_bytes())).as_bytes())
        .unwrap_or_else(|e| fail(&format!("key: {e}")));
    atomic_write(&pub_path, format!("{}\n", hex(&vk.to_bytes())).as_bytes())
        .unwrap_or_else(|e| fail(&format!("pub: {e}")));
    println!(
        "server_key_written key={} pubkey={}",
        key_path.display(),
        pub_path.display()
    );
}

struct ServerCtx {
    net: Netlist,
    model_sha: [u8; 32],
    sk: ed25519_dalek::SigningKey,
    vk_bytes: [u8; 32],
    tamper_table: bool,
    tamper_ot: bool,
    fixed_nonce: Option<[u8; 16]>,
    outdir: PathBuf,
    multi: bool,
}

struct SessionInfo {
    index: usize,
    table_sha256: String,
    table_rows: usize,
    table_bytes: usize,
    garble_ms: u128,
    session_ms: u128,
    client_nonce: String,
    transcript_sha256: String,
}

fn handle_session(
    stream: &mut TcpStream,
    peer: SocketAddr,
    ctx: &ServerCtx,
    rng: &mut Rng,
    session_index: usize,
    t_all: Instant,
) -> Result<SessionInfo, String> {
    let t_conn = Instant::now();
    let net = &ctx.net;
    let private_wires = net.private_input_wires();
    if private_wires.len() != model_params().bits {
        return Err(format!(
            "netlist has {} private input wires, model has {} bits",
            private_wires.len(),
            model_params().bits
        ));
    }
    let g = garble(net, rng).map_err(|e| format!("garble: {e}"))?;
    let t_garbled = Instant::now();
    let mut tables = tables_message(net, &g);
    let rows_total = net.nrows_total();
    let mut tampered_table = false;
    if ctx.tamper_table {
        // Corrupt every forward row of gate 0: the active row is always hit.
        let n0 = net.gates[0].nrows();
        for r in 0..n0 {
            tables.table_blob[r * LABEL_LEN] ^= 0x5a;
        }
        tampered_table = true;
    }
    let table_sha = sha256(&tables.table_blob);
    let tables_payload = tables.encode();
    let hello_nonce: [u8; 16] = match &ctx.fixed_nonce {
        Some(n) => *n,
        None => {
            let l = rng.label()?;
            let mut n = [0u8; 16];
            n.copy_from_slice(&l);
            n
        }
    };
    let hello = Hello {
        version: PROTOCOL_VERSION,
        server_nonce: hello_nonce,
        model_sha256: ctx.model_sha,
        netlist_sha256: unhex(&net.netlist_sha256)?
            .as_slice()
            .try_into()
            .map_err(|_| "netlist_sha256 is not 32 bytes".to_string())?,
        pubkey: ctx.vk_bytes,
    };

    let out_dir = if ctx.multi {
        let d = ctx.outdir.join(format!("session-{session_index:02}"));
        std::fs::create_dir_all(&d).map_err(|e| format!("mkdir session dir: {e}"))?;
        d
    } else {
        ctx.outdir.clone()
    };

    let mut transcript: Vec<(u8, Vec<u8>)> = Vec::new();
    let mut trace_lines: Vec<String> = Vec::new();
    let log_trace = |tag: u8,
                     from_server: bool,
                     payload: &[u8],
                     transcript: &mut Vec<(u8, Vec<u8>)>,
                     trace: &mut Vec<String>| {
        let (from, to) = if from_server {
            ("Server", "Client")
        } else {
            ("Client", "Server")
        };
        let h = sha256(payload);
        trace.push(format!(
            "{{\"from\":\"{}\",\"to\":\"{}\",\"label\":\"{}\"}}",
            from,
            to,
            label_for_tag(tag)
        ));
        if tag != MSG_CERT {
            transcript.push((tag, payload.to_vec()));
        }
        eprintln!(
            "[server] session {}: {} -> {} {} bytes {} sha256={}",
            session_index,
            from,
            to,
            payload.len(),
            label_for_tag(tag),
            hex(&h)
        );
    };

    // 1. hello
    let hello_payload = hello.encode();
    send_msg(stream, MSG_HELLO, &hello_payload)?;
    log_trace(MSG_HELLO, true, &hello_payload, &mut transcript, &mut trace_lines);

    // 2. ot_req
    let (tag, req_payload) = recv_msg(stream)?;
    if tag != MSG_OT_REQ {
        return Err(format!("expected ot_req, got tag {tag}"));
    }
    log_trace(MSG_OT_REQ, false, &req_payload, &mut transcript, &mut trace_lines);
    let (client_nonce, a_points) = ot_req_decode(&req_payload)?;
    if a_points.len() != private_wires.len() {
        return Err(format!(
            "ot_req has {} points, expected {}",
            a_points.len(),
            private_wires.len()
        ));
    }

    // 3. ot_rep
    let mut rep_payload = Vec::with_capacity(a_points.len() * 64);
    for (k, w) in private_wires.iter().enumerate() {
        let (l0, l1) = g.initial_pairs[*w];
        let mut reply = ot_sender_reply(rng, &a_points[k], &l0, &l1)?;
        if ctx.tamper_ot && k == 0 {
            reply[32] ^= 0x33;
            reply[48] ^= 0x33;
        }
        rep_payload.extend_from_slice(&reply);
    }
    send_msg(stream, MSG_OT_REP, &rep_payload)?;
    log_trace(MSG_OT_REP, true, &rep_payload, &mut transcript, &mut trace_lines);

    // 4. tables
    send_msg(stream, MSG_TABLES, &tables_payload)?;
    log_trace(MSG_TABLES, true, &tables_payload, &mut transcript, &mut trace_lines);

    // 5. ack
    let (tag, ack_payload) = recv_msg(stream)?;
    if tag != MSG_ACK {
        return Err(format!("expected ack, got tag {tag}"));
    }
    if ack_payload.len() != 48 {
        return Err("ack length".into());
    }
    let mut ack_nonce = [0u8; 16];
    ack_nonce.copy_from_slice(&ack_payload[..16]);
    if ack_nonce != client_nonce {
        return Err("ack client nonce mismatch".into());
    }
    log_trace(MSG_ACK, false, &ack_payload, &mut transcript, &mut trace_lines);
    let ack_hex = hex(&ack_payload[16..48]);
    let transcript_sha = transcript_hash(&transcript);
    let fields = CertFields {
        model_sha256: hex(&ctx.model_sha),
        netlist_sha256: net.netlist_sha256.clone(),
        table_sha256: hex(&table_sha),
        ot_rounds: private_wires.len(),
        server_nonce: hex(&hello_nonce),
        client_nonce: hex(&client_nonce),
        ack_digest: ack_hex.clone(),
        transcript_sha256: hex(&transcript_sha),
    };
    let cert_txt = sign_cert(&ctx.sk, &fields);

    // 6. cert
    send_msg(stream, MSG_CERT, cert_txt.as_bytes())?;
    log_trace(MSG_CERT, true, cert_txt.as_bytes(), &mut transcript, &mut trace_lines);

    // artifacts
    atomic_write(&out_dir.join("cert.json"), cert_txt.as_bytes())?;
    atomic_write(
        &out_dir.join("trace.jsonl"),
        (trace_lines.join("\n") + "\n").as_bytes(),
    )?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let server_json = format!(
        "{{\n  \"protocol\": \"sealed-inference-v2\",\n  \"protocol_version\": {},\n  \"gates\": {},\n  \"wires\": {},\n  \"table_rows\": {},\n  \"table_bytes\": {},\n  \"ot_rounds\": {},\n  \"model_bits\": {},\n  \"model_sha256\": \"{}\",\n  \"netlist_sha256\": \"{}\",\n  \"table_sha256\": \"{}\",\n  \"server_nonce\": \"{}\",\n  \"client_nonce\": \"{}\",\n  \"ack_digest\": \"{}\",\n  \"transcript_sha256\": \"{}\",\n  \"server_pubkey\": \"{}\",\n  \"tamper_table\": {},\n  \"tamper_ot\": {},\n  \"fresh_labels\": true,\n  \"garbling_ms\": {},\n  \"session_ms\": {},\n  \"total_ms\": {},\n  \"unix_time\": {}\n}}\n",
        PROTOCOL_VERSION,
        net.gates.len(),
        net.wires,
        rows_total,
        tables_payload.len(),
        private_wires.len(),
        model_params().bits,
        hex(&ctx.model_sha),
        net.netlist_sha256,
        hex(&table_sha),
        hex(&hello_nonce),
        hex(&client_nonce),
        ack_hex,
        hex(&transcript_sha),
        hex(&ctx.vk_bytes),
        tampered_table,
        ctx.tamper_ot,
        t_garbled.duration_since(t_conn).as_millis(),
        t_conn.elapsed().as_millis(),
        t_all.elapsed().as_millis(),
        now
    );
    atomic_write(&out_dir.join("server.json"), server_json.as_bytes())?;
    eprintln!(
        "[server] session {} complete peer={} rows={} bytes={} garbling_ms={} session_ms={}",
        session_index,
        peer,
        rows_total,
        tables_payload.len(),
        t_garbled.duration_since(t_conn).as_millis(),
        t_conn.elapsed().as_millis()
    );
    Ok(SessionInfo {
        index: session_index,
        table_sha256: hex(&table_sha),
        table_rows: rows_total,
        table_bytes: tables_payload.len(),
        garble_ms: t_garbled.duration_since(t_conn).as_millis(),
        session_ms: t_conn.elapsed().as_millis(),
        client_nonce: hex(&client_nonce),
        transcript_sha256: hex(&transcript_sha),
    })
}

fn serve_cmd(args: &HashMap<String, String>) {
    let listen = args
        .get("listen")
        .cloned()
        .unwrap_or_else(|| "127.0.0.1:19441".to_string());
    let netlist_path = PathBuf::from(
        args.get("netlist")
            .cloned()
            .unwrap_or_else(|| "artifacts/model.net.json".to_string()),
    );
    let model_path = PathBuf::from(
        args.get("model")
            .cloned()
            .unwrap_or_else(|| "src/model.cy".to_string()),
    );
    let ephemeral = flag(args, "ephemeral-key");
    let key_path = PathBuf::from(
        args.get("key")
            .cloned()
            .unwrap_or_else(|| "artifacts/server.key".to_string()),
    );
    let outdir = PathBuf::from(
        args.get("outdir")
            .cloned()
            .unwrap_or_else(|| "artifacts/runs/run1".to_string()),
    );
    let pubkey_path = args
        .get("pubkey")
        .map(PathBuf::from)
        .unwrap_or_else(|| outdir.join("server.pub"));
    let tamper_table = flag(args, "tamper-table");
    let tamper_ot = flag(args, "tamper-ot");
    let seed_hex = args.get("seed").cloned();
    let fixed_nonce = args.get("server-nonce").cloned();
    let max_sessions: usize = args
        .get("max-sessions")
        .map(|v| {
            v.parse()
                .unwrap_or_else(|_| fail("--max-sessions must be a positive integer"))
        })
        .unwrap_or(1);
    if max_sessions == 0 {
        fail("--max-sessions must be >= 1");
    }
    let idle_ms: u64 = args
        .get("idle-ms")
        .map(|v| v.parse().unwrap_or_else(|_| fail("--idle-ms bad")))
        .unwrap_or(60_000);
    if max_sessions > 1 && fixed_nonce.is_some() {
        fail("--server-nonce is only valid with a single session");
    }
    std::fs::create_dir_all(&outdir).unwrap_or_else(|e| fail(&format!("mkdir outdir: {e}")));

    let t_all = Instant::now();
    let net = load_netlist(&netlist_path).unwrap_or_else(|e| fail(&e));
    let model_sha = sha256_file(&model_path).unwrap_or_else(|e| fail(&e));
    let netlist_sha = unhex(&net.netlist_sha256).unwrap_or_else(|e| fail(&e));
    if netlist_sha.len() != 32 {
        fail("netlist_sha256 is not 32 bytes");
    }
    let private_wires = net.private_input_wires();
    if private_wires.len() != model_params().bits {
        fail(&format!(
            "expected {} private input wires, got {}",
            model_params().bits,
            private_wires.len()
        ));
    }
    let mut rng = match &seed_hex {
        Some(h) => {
            let b = unhex(h).unwrap_or_else(|e| fail(&e));
            if b.len() != 32 {
                fail("--seed must be 32 bytes hex");
            }
            let mut s = [0u8; 32];
            s.copy_from_slice(&b);
            Rng::seeded(s)
        }
        None => Rng::os().unwrap_or_else(|e| fail(&e)),
    };
    let (sk, vk) = if ephemeral {
        let (sk, vk) = keygen(&mut rng).unwrap_or_else(|e| fail(&e));
        if let Some(parent) = pubkey_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        atomic_write(&pubkey_path, format!("{}\n", hex(&vk.to_bytes())).as_bytes())
            .unwrap_or_else(|e| fail(&format!("write ephemeral pubkey: {e}")));
        println!(
            "sealed-server ephemeral_key pubkey={}",
            pubkey_path.display()
        );
        (sk, vk)
    } else {
        let key_hex = std::fs::read_to_string(&key_path)
            .unwrap_or_else(|e| fail(&format!("read key: {e}")));
        let key_bytes = unhex(&key_hex).unwrap_or_else(|e| fail(&e));
        if key_bytes.len() != 32 {
            fail("key must be 32 bytes hex");
        }
        let mut seed = [0u8; 32];
        seed.copy_from_slice(&key_bytes);
        let sk = ed25519_dalek::SigningKey::from_bytes(&seed);
        let vk = sk.verifying_key();
        (sk, vk)
    };
    let fixed_nonce_bytes: Option<[u8; 16]> = match &fixed_nonce {
        Some(h) => {
            let b = unhex(h).unwrap_or_else(|e| fail(&e));
            if b.len() != 16 {
                fail("--server-nonce must be 16 bytes hex");
            }
            let mut n = [0u8; 16];
            n.copy_from_slice(&b);
            Some(n)
        }
        None => None,
    };
    let ctx = ServerCtx {
        net,
        model_sha,
        sk,
        vk_bytes: vk.to_bytes(),
        tamper_table,
        tamper_ot,
        fixed_nonce: fixed_nonce_bytes,
        outdir: outdir.clone(),
        multi: max_sessions > 1,
    };
    let listener = TcpListener::bind(&listen).unwrap_or_else(|e| fail(&format!("bind {listen}: {e}")));
    listener
        .set_nonblocking(true)
        .unwrap_or_else(|e| fail(&format!("nonblocking: {e}")));
    println!(
        "sealed-server listening on {listen} protocol=v2 max_sessions={} ephemeral_key={} model_sha256={} netlist_sha256={}",
        max_sessions,
        ephemeral,
        hex(&ctx.model_sha),
        ctx.net.netlist_sha256
    );
    let _ = std::io::stdout().flush();

    let mut successes = 0usize;
    let mut errors = 0usize;
    let mut total_table_bytes = 0usize;
    let mut infos: Vec<SessionInfo> = Vec::new();
    let mut last_activity = Instant::now();
    while successes < max_sessions {
        match listener.accept() {
            Ok((mut stream, peer)) => {
                stream.set_nonblocking(false).ok();
                let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(60)));
                last_activity = Instant::now();
                let outcome = handle_session(&mut stream, peer, &ctx, &mut rng, successes, t_all);
                match outcome {
                    Ok(info) => {
                        successes += 1;
                        total_table_bytes += info.table_bytes;
                        infos.push(info);
                    }
                    Err(e) => {
                        errors += 1;
                        eprintln!("[server] session error: {e}");
                    }
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if last_activity.elapsed().as_millis() as u64 >= idle_ms {
                    fail(&format!(
                        "accept timeout after {idle_ms} ms: {} of {} sessions completed",
                        successes, max_sessions
                    ));
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => fail(&format!("accept: {e}")),
        }
    }
    if max_sessions > 1 {
        let rows: Vec<String> = infos
            .iter()
            .map(|i| {
                format!(
                    "{{\"index\":{},\"table_sha256\":\"{}\",\"table_rows\":{},\"table_bytes\":{},\"garbling_ms\":{},\"session_ms\":{},\"client_nonce\":\"{}\",\"transcript_sha256\":\"{}\"}}",
                    i.index,
                    i.table_sha256,
                    i.table_rows,
                    i.table_bytes,
                    i.garble_ms,
                    i.session_ms,
                    i.client_nonce,
                    i.transcript_sha256
                )
            })
            .collect();
        let summary = format!(
            "{{\n  \"protocol\": \"sealed-inference-v2\",\n  \"protocol_version\": {},\n  \"sessions_ok\": {},\n  \"sessions_error\": {},\n  \"max_sessions\": {},\n  \"ephemeral_key\": {},\n  \"model_bits\": {},\n  \"table_rows\": {},\n  \"total_table_bytes\": {},\n  \"total_ms\": {},\n  \"sessions\": [{}]\n}}\n",
            PROTOCOL_VERSION,
            successes,
            errors,
            max_sessions,
            ephemeral,
            model_params().bits,
            ctx.net.nrows_total(),
            total_table_bytes,
            t_all.elapsed().as_millis(),
            rows.join(",")
        );
        atomic_write(&outdir.join("server_summary.json"), summary.as_bytes())
            .unwrap_or_else(|e| fail(&format!("write summary: {e}")));
    }
    eprintln!(
        "[server] done sessions_ok={} sessions_error={} total_ms={}",
        successes,
        errors,
        t_all.elapsed().as_millis()
    );
    let _ = total_table_bytes;
}
