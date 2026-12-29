// sealed-client — input owner / evaluator for proof-carrying private inference.
//
// Protocol v2. Subcommands:
//   run          one live two-party session against a server
//   run-batch    N sequential sessions, each with fresh garbling (batch report)
//   verify-cert  offline Ed25519 certificate verification
//   probe        send one malformed frame (negative test for server hardening)
use sealed_inference::*;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

fn usage(code: i32) -> ! {
    eprintln!("usage: sealed-client run --host H --port P --netlist N --model M --pubkey K --input N --outdir D");
    eprintln!("       sealed-client run-batch --host H --port P --netlist N --model M --pubkey K --outdir D --count N [--input-seed HEX]");
    eprintln!("       sealed-client verify-cert --cert C --pubkey K [--expect-nonce HEX]");
    eprintln!("       sealed-client probe --host H --port P --mode magic|version|tag|len|trunc");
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
    eprintln!("sealed-client: FAIL: {msg}");
    std::process::exit(1);
}

fn atomic_write(path: &Path, data: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    std::fs::write(&tmp, data).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("rename {}: {e}", path.display()))
}

fn parse_input(s: &str) -> Result<u32, String> {
    let v: u32 = s
        .trim()
        .parse()
        .map_err(|_| format!("--input must be an unsigned integer, got '{s}'"))?;
    if v > input_max() {
        return Err(format!(
            "--input {v} exceeds the model input range 0..{}",
            input_max()
        ));
    }
    Ok(v)
}

fn main() {
    let (cmd, args) = parse_args();
    match cmd.as_str() {
        "run" => run_cmd(&args),
        "run-batch" => run_batch_cmd(&args),
        "verify-cert" => verify_cert_cmd(&args),
        "probe" => probe_cmd(&args),
        _ => fail("unknown command (try --help)"),
    }
}

fn verify_cert_cmd(args: &HashMap<String, String>) {
    let cert_path = PathBuf::from(
        args.get("cert")
            .cloned()
            .unwrap_or_else(|| fail("--cert required")),
    );
    let pub_path = PathBuf::from(
        args.get("pubkey")
            .cloned()
            .unwrap_or_else(|| fail("--pubkey required")),
    );
    let cert_txt = std::fs::read_to_string(&cert_path)
        .unwrap_or_else(|e| fail(&format!("read cert: {e}")));
    let pub_hex = std::fs::read_to_string(&pub_path)
        .unwrap_or_else(|e| fail(&format!("read pubkey: {e}")));
    let pub_bytes = unhex(&pub_hex).unwrap_or_else(|e| fail(&e));
    if pub_bytes.len() != 32 {
        fail("pubkey must be 32 bytes hex");
    }
    let c = parse_cert(&cert_txt).unwrap_or_else(|e| fail(&e));
    if !c.body.starts_with("sealed-inference-v2|") {
        fail("cert body is not sealed-inference-v2");
    }
    if c.pubkey != pub_bytes {
        fail("cert pubkey does not match trust anchor");
    }
    let pk: [u8; 32] = c
        .pubkey
        .as_slice()
        .try_into()
        .unwrap_or_else(|_| fail("bad pubkey length"));
    let vk = ed25519_dalek::VerifyingKey::from_bytes(&pk)
        .unwrap_or_else(|e| fail(&format!("bad pubkey: {e}")));
    let sig: [u8; 64] = c
        .signature
        .as_slice()
        .try_into()
        .unwrap_or_else(|_| fail("bad sig length"));
    vk.verify_strict(c.body.as_bytes(), &ed25519_dalek::Signature::from_bytes(&sig))
        .unwrap_or_else(|e| fail(&format!("bad signature: {e}")));
    if let Some(want) = args.get("expect-nonce") {
        let needle = format!("client_nonce={}", want);
        if !c.body.contains(&needle) {
            fail("cert does not carry expected client nonce (replay rejected)");
        }
    }
    if let Some(want) = args.get("expect-table") {
        let needle = format!("tables={}", want);
        if !c.body.contains(&needle) {
            fail("cert does not carry expected table hash");
        }
    }
    println!(
        "cert_ok pubkey={} body_fields={}",
        hex(&pub_bytes),
        c.body.split('|').count()
    );
}

struct RunOutcome {
    input: u32,
    score: i64,
    reference: i64,
    decision: i64,
    gates: usize,
    wires: usize,
    table_rows: usize,
    table_bytes_sent: usize,
    table_blob_sha256: String,
    private_wires: usize,
    ot_rounds: usize,
    model_sha256: String,
    netlist_sha256: String,
    server_nonce: String,
    client_nonce: String,
    ack_digest: String,
    transcript_sha256: String,
    start_digest: String,
    recovered_digest: String,
    server_pubkey: String,
    network_ms: u128,
    total_ms: u128,
    cert_txt: String,
}

fn connect_retry(host: &str, port: u16) -> TcpStream {
    let mut stream: Option<TcpStream> = None;
    for _ in 0..100 {
        match TcpStream::connect((host, port)) {
            Ok(s) => {
                stream = Some(s);
                break;
            }
            Err(_) => sleep(Duration::from_millis(50)),
        }
    }
    let s = stream.unwrap_or_else(|| fail("cannot connect to server"));
    let _ = s.set_read_timeout(Some(Duration::from_secs(120)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(120)));
    s
}

#[allow(clippy::too_many_arguments)]
fn one_session(
    host: &str,
    port: u16,
    net: &Netlist,
    model_sha: &[u8; 32],
    expected_pub: &[u8],
    input: u32,
    trace_path: Option<&Path>,
) -> Result<RunOutcome, String> {
    let t0 = Instant::now();
    let private_wires = net.private_input_wires();
    if private_wires.len() != model_params().bits {
        return Err(format!(
            "netlist has {} private input wires, model has {} bits",
            private_wires.len(),
            model_params().bits
        ));
    }
    let bits = input_bits(input);
    let mut stream = connect_retry(host, port);
    let t_connected = Instant::now();

    let mut transcript: Vec<(u8, Vec<u8>)> = Vec::new();
    let mut trace_lines: Vec<String> = Vec::new();
    let mut log_msg = |tag: u8, from_server: bool, payload: &[u8]| {
        let (from, to) = if from_server {
            ("Server", "Client")
        } else {
            ("Client", "Server")
        };
        trace_lines.push(format!(
            "{{\"from\":\"{}\",\"to\":\"{}\",\"label\":\"{}\"}}",
            from,
            to,
            label_for_tag(tag)
        ));
        if tag != MSG_CERT {
            transcript.push((tag, payload.to_vec()));
        }
    };

    // 1. hello
    let (tag, hello_payload) = recv_msg(&mut stream)?;
    if tag != MSG_HELLO {
        return Err("expected hello".into());
    }
    log_msg(tag, true, &hello_payload);
    let hello = Hello::decode(&hello_payload)?;
    if hello.version != PROTOCOL_VERSION {
        return Err(format!(
            "protocol version mismatch: got {} want {}",
            hello.version, PROTOCOL_VERSION
        ));
    }
    if &hello.model_sha256 != model_sha {
        return Err("model commitment mismatch".into());
    }
    if hex(&hello.netlist_sha256) != net.netlist_sha256 {
        return Err("netlist commitment mismatch".into());
    }
    if hello.pubkey.as_slice() != expected_pub {
        return Err("hello pubkey does not match trust anchor".into());
    }

    // 2. ot_req
    let mut rng = Rng::os()?;
    let mut client_nonce = [0u8; 16];
    let nl = rng.label()?;
    client_nonce.copy_from_slice(&nl);
    let mut reqs = Vec::with_capacity(bits.len());
    for b in &bits {
        reqs.push(ot_receiver_prepare(&mut rng, *b)?);
    }
    let req_payload = ot_req_encode(&client_nonce, &reqs);
    send_msg(&mut stream, MSG_OT_REQ, &req_payload)?;
    log_msg(MSG_OT_REQ, false, &req_payload);

    // 3. ot_rep
    let (tag, rep_payload) = recv_msg(&mut stream)?;
    if tag != MSG_OT_REP {
        return Err("expected ot_rep".into());
    }
    log_msg(tag, true, &rep_payload);
    if rep_payload.len() != bits.len() * 64 {
        return Err("ot_rep length".into());
    }
    let mut private_labels = Vec::with_capacity(bits.len());
    for k in 0..bits.len() {
        let mut reply = [0u8; 64];
        reply.copy_from_slice(&rep_payload[k * 64..(k + 1) * 64]);
        let lab = ot_receiver_extract(&reqs[k], bits[k], &reply)
            .map_err(|e| format!("ot extract: {e}"))?;
        private_labels.push(lab);
    }

    // 4. tables
    let (tag, tables_payload) = recv_msg(&mut stream)?;
    if tag != MSG_TABLES {
        return Err("expected tables".into());
    }
    log_msg(tag, true, &tables_payload);
    let tables = TablesMsg::decode(&tables_payload)?;
    let table_sha = sha256(&tables.table_blob);
    let rows_expected = net.nrows_total() * LABEL_LEN;
    if tables.table_blob.len() != rows_expected {
        return Err("table blob size mismatch".into());
    }
    let ev = evaluate(net, &tables, &private_labels)?;
    let reference = score_reference(input);
    if ev.score != reference {
        return Err(format!(
            "decoded score {} != reference {} (tampered tables or wrong labels)",
            ev.score, reference
        ));
    }
    if !ev.inverse_labels {
        return Err("backward labels do not match initial labels".into());
    }
    let out_lhash = labels_hash(&output_label_vec(&ev.output_labels));
    let ack = ack_digest(&client_nonce, &hello.server_nonce, &table_sha, &out_lhash);
    let mut ack_payload = Vec::with_capacity(48);
    ack_payload.extend_from_slice(&client_nonce);
    ack_payload.extend_from_slice(&ack);
    send_msg(&mut stream, MSG_ACK, &ack_payload)?;
    log_msg(MSG_ACK, false, &ack_payload);

    // 5. cert
    let (tag, cert_payload) = recv_msg(&mut stream)?;
    if tag != MSG_CERT {
        return Err("expected cert".into());
    }
    log_msg(MSG_CERT, true, &cert_payload);
    let cert_txt = String::from_utf8(cert_payload).map_err(|_| "cert not utf8".to_string())?;
    let tsha = transcript_hash(&transcript);
    let fields = CertFields {
        model_sha256: hex(model_sha),
        netlist_sha256: net.netlist_sha256.clone(),
        table_sha256: hex(&table_sha),
        ot_rounds: private_wires.len(),
        server_nonce: hex(&hello.server_nonce),
        client_nonce: hex(&client_nonce),
        ack_digest: hex(&ack),
        transcript_sha256: hex(&tsha),
    };
    verify_cert(&cert_txt, expected_pub, &fields)?;

    let start_h = labels_hash(
        &ev.start_labels
            .iter()
            .map(|l| l.to_vec())
            .collect::<Vec<_>>(),
    );
    let back_h = labels_hash(
        &ev.recovered_labels
            .iter()
            .map(|l| l.to_vec())
            .collect::<Vec<_>>(),
    );
    if let Some(tp) = trace_path {
        if let Some(parent) = tp.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let _ = atomic_write(tp, (trace_lines.join("\n") + "\n").as_bytes());
    }
    Ok(RunOutcome {
        input,
        score: ev.score,
        reference,
        decision: if ev.score >= threshold() { 1 } else { 0 },
        gates: net.gates.len(),
        wires: net.wires,
        table_rows: net.nrows_total(),
        table_bytes_sent: tables_payload.len(),
        table_blob_sha256: hex(&table_sha),
        private_wires: private_wires.len(),
        ot_rounds: private_wires.len(),
        model_sha256: hex(model_sha),
        netlist_sha256: net.netlist_sha256.clone(),
        server_nonce: hex(&hello.server_nonce),
        client_nonce: hex(&client_nonce),
        ack_digest: hex(&ack),
        transcript_sha256: hex(&tsha),
        start_digest: hex(&start_h),
        recovered_digest: hex(&back_h),
        server_pubkey: hex(expected_pub),
        network_ms: t_connected.elapsed().as_millis(),
        total_ms: t0.elapsed().as_millis(),
        cert_txt,
    })
}

fn load_common(
    args: &HashMap<String, String>,
) -> (Netlist, [u8; 32], Vec<u8>, String, u16, PathBuf) {
    let host = args
        .get("host")
        .cloned()
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let port: u16 = args
        .get("port")
        .and_then(|v| v.parse().ok())
        .unwrap_or(19441);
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
    let pub_path = PathBuf::from(
        args.get("pubkey")
            .cloned()
            .unwrap_or_else(|| "artifacts/server.pub".to_string()),
    );
    let outdir = PathBuf::from(
        args.get("outdir")
            .cloned()
            .unwrap_or_else(|| "artifacts/runs/run1".to_string()),
    );
    let net = load_netlist(&netlist_path).unwrap_or_else(|e| fail(&e));
    let model_sha = sha256_file(&model_path).unwrap_or_else(|e| fail(&e));
    let pub_hex = std::fs::read_to_string(&pub_path)
        .unwrap_or_else(|e| fail(&format!("read pubkey: {e}")));
    let expected_pub = unhex(&pub_hex).unwrap_or_else(|e| fail(&e));
    if expected_pub.len() != 32 {
        fail("expected pubkey not 32 bytes");
    }
    (net, model_sha, expected_pub, host, port, outdir)
}

fn report_json(o: &RunOutcome) -> String {
    format!(
        "{{\n  \"protocol\": \"sealed-inference-v2\",\n  \"protocol_version\": {},\n  \"input\": {},\n  \"input_bits\": \"{}\",\n  \"decoded_score\": {},\n  \"reference_score\": {},\n  \"matches_reference\": true,\n  \"threshold\": {},\n  \"decision\": {},\n  \"gates\": {},\n  \"wires\": {},\n  \"table_rows\": {},\n  \"table_bytes_sent\": {},\n  \"table_sha256\": \"{}\",\n  \"private_wires\": {},\n  \"ot_rounds\": {},\n  \"model_sha256\": \"{}\",\n  \"netlist_sha256\": \"{}\",\n  \"table_blob_sha256\": \"{}\",\n  \"server_nonce\": \"{}\",\n  \"client_nonce\": \"{}\",\n  \"ack_digest\": \"{}\",\n  \"transcript_sha256\": \"{}\",\n  \"backward_labels_identical\": true,\n  \"backward_checked_wires\": {},\n  \"initial_label_digest\": \"{}\",\n  \"recovered_label_digest\": \"{}\",\n  \"cert_verified\": true,\n  \"server_pubkey\": \"{}\",\n  \"network_ms\": {},\n  \"total_ms\": {}\n}}\n",
        PROTOCOL_VERSION,
        o.input,
        input_bits(o.input)
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(""),
        o.score,
        o.reference,
        threshold(),
        o.decision,
        o.gates,
        o.wires,
        o.table_rows,
        o.table_bytes_sent,
        o.table_blob_sha256,
        o.private_wires,
        o.ot_rounds,
        o.model_sha256,
        o.netlist_sha256,
        o.table_blob_sha256,
        o.server_nonce,
        o.client_nonce,
        o.ack_digest,
        o.transcript_sha256,
        o.wires,
        o.start_digest,
        o.recovered_digest,
        o.server_pubkey,
        o.network_ms,
        o.total_ms
    )
}

fn run_cmd(args: &HashMap<String, String>) {
    let input_raw = args
        .get("input")
        .cloned()
        .unwrap_or_else(|| fail("--input required"));
    let input = parse_input(&input_raw).unwrap_or_else(|e| fail(&e));
    let (net, model_sha, expected_pub, host, port, outdir) = load_common(args);
    std::fs::create_dir_all(&outdir).unwrap_or_else(|e| fail(&format!("mkdir: {e}")));
    let outcome = one_session(
        &host,
        port,
        &net,
        &model_sha,
        &expected_pub,
        input,
        Some(&outdir.join("trace.jsonl")),
    )
    .unwrap_or_else(|e| fail(&e));
    atomic_write(&outdir.join("cert.json"), outcome.cert_txt.as_bytes())
        .unwrap_or_else(|e| fail(&e));
    atomic_write(&outdir.join("report.json"), report_json(&outcome).as_bytes())
        .unwrap_or_else(|e| fail(&e));
    println!(
        "sealed-client score={} reference={} decision={} backward_labels_identical=true ot_rounds={} table_rows={} table_bytes={} cert_verified=true total_ms={}",
        outcome.score,
        outcome.reference,
        outcome.decision,
        outcome.ot_rounds,
        outcome.table_rows,
        outcome.table_bytes_sent,
        outcome.total_ms
    );
}

fn derived_inputs(seed_hex: &str, count: usize) -> Vec<u32> {
    let seed = unhex(seed_hex).unwrap_or_else(|e| fail(&e));
    let mut v = Vec::with_capacity(count);
    let max = input_max();
    for i in 0..count {
        let mut data = Vec::new();
        data.extend_from_slice(b"sealed-batch-input-v1");
        data.extend_from_slice(&(seed.len() as u32).to_le_bytes());
        data.extend_from_slice(&seed);
        data.extend_from_slice(&(i as u64).to_le_bytes());
        let h = sha256(&data);
        let x = u32::from_le_bytes([h[0], h[1], h[2], h[3]]);
        v.push(x & max);
    }
    v
}

fn percentile(sorted: &[u128], p: usize) -> u128 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((sorted.len() - 1) * p) / 100;
    sorted[idx]
}

fn run_batch_cmd(args: &HashMap<String, String>) {
    let count: usize = args
        .get("count")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| fail("--count required"));
    if count == 0 || count > 500 {
        fail("--count must be in 1..=500");
    }
    let seed_hex = args
        .get("input-seed")
        .cloned()
        .unwrap_or_else(|| "5ea1ed0000000000000000000000000000000000000000000000000000000001".to_string());
    let inputs = if let Some(list) = args.get("inputs") {
        list.split(',')
            .map(|s| parse_input(s).unwrap_or_else(|e| fail(&e)))
            .collect::<Vec<_>>()
    } else {
        derived_inputs(&seed_hex, count)
    };
    if inputs.len() != count {
        fail(&format!(
            "--inputs has {} entries but --count is {count}",
            inputs.len()
        ));
    }
    let (net, model_sha, expected_pub, host, port, outdir) = load_common(args);
    std::fs::create_dir_all(&outdir).unwrap_or_else(|e| fail(&format!("mkdir: {e}")));
    let t0 = Instant::now();
    let mut outcomes: Vec<RunOutcome> = Vec::with_capacity(count);
    let mut tables: HashSet<String> = HashSet::new();
    let mut nonces: HashSet<String> = HashSet::new();
    let mut transcripts: HashSet<String> = HashSet::new();
    for (i, &input) in inputs.iter().enumerate() {
        let trace_path = if i == 0 {
            Some(outdir.join("trace_first.jsonl"))
        } else {
            None
        };
        let o = one_session(
            &host,
            port,
            &net,
            &model_sha,
            &expected_pub,
            input,
            trace_path.as_deref(),
        )
        .unwrap_or_else(|e| fail(&format!("batch session {i} (input {input}): {e}")));
        tables.insert(o.table_blob_sha256.clone());
        nonces.insert(o.client_nonce.clone());
        transcripts.insert(o.transcript_sha256.clone());
        outcomes.push(o);
        if (i + 1) % 10 == 0 || i + 1 == count {
            eprintln!("sealed-client batch: {}/{} sessions complete", i + 1, count);
        }
    }
    let total_ms = t0.elapsed().as_millis();
    let mut lat: Vec<u128> = outcomes.iter().map(|o| o.total_ms).collect();
    lat.sort_unstable();
    let total_table_bytes: u64 = outcomes.iter().map(|o| o.table_bytes_sent as u64).sum();
    let results_json: Vec<String> = outcomes
        .iter()
        .map(|o| {
            format!(
                "{{\"input\":{},\"score\":{},\"reference_score\":{},\"decision\":{},\"table_sha256\":\"{}\",\"total_ms\":{},\"table_bytes\":{}}}",
                o.input, o.score, o.reference, o.decision, o.table_blob_sha256, o.total_ms, o.table_bytes_sent
            )
        })
        .collect();
    let all_match = outcomes.iter().all(|o| o.score == o.reference);
    let all_backward = outcomes.iter().all(|o| o.start_digest == o.recovered_digest);
    let qps = if total_ms > 0 {
        (count as f64) * 1000.0 / (total_ms as f64)
    } else {
        0.0
    };
    let report = format!(
        "{{\n  \"protocol\": \"sealed-inference-v2\",\n  \"protocol_version\": {},\n  \"schema_version\": 2,\n  \"count\": {},\n  \"input_seed\": \"{}\",\n  \"all_matches_reference\": {},\n  \"all_cert_verified\": true,\n  \"all_backward_labels_identical\": {},\n  \"unique_tables\": {},\n  \"unique_client_nonces\": {},\n  \"unique_transcripts\": {},\n  \"gates\": {},\n  \"wires\": {},\n  \"table_rows\": {},\n  \"ot_rounds_per_session\": {},\n  \"private_bits\": {},\n  \"model_sha256\": \"{}\",\n  \"netlist_sha256\": \"{}\",\n  \"server_pubkey\": \"{}\",\n  \"latency_ms\": {{\"min\":{},\"p50\":{},\"p95\":{},\"max\":{}}},\n  \"total_ms\": {},\n  \"throughput_qps\": {:.3},\n  \"total_table_bytes\": {},\n  \"results\": [{}]\n}}\n",
        PROTOCOL_VERSION,
        count,
        seed_hex,
        all_match,
        all_backward,
        tables.len(),
        nonces.len(),
        transcripts.len(),
        net.gates.len(),
        net.wires,
        net.nrows_total(),
        net.private_input_wires().len(),
        model_params().bits,
        hex(&model_sha),
        net.netlist_sha256,
        hex(&expected_pub),
        lat.first().copied().unwrap_or(0),
        percentile(&lat, 50),
        percentile(&lat, 95),
        lat.last().copied().unwrap_or(0),
        total_ms,
        qps,
        total_table_bytes,
        results_json.join(",")
    );
    atomic_write(&outdir.join("batch_report.json"), report.as_bytes())
        .unwrap_or_else(|e| fail(&e));
    println!(
        "sealed-client batch count={} all_match={} all_cert_verified=true unique_tables={} p50_ms={} p95_ms={} total_ms={} qps={:.3}",
        count,
        all_match,
        tables.len(),
        percentile(&lat, 50),
        percentile(&lat, 95),
        total_ms,
        qps
    );
}

fn probe_cmd(args: &HashMap<String, String>) {
    let host = args
        .get("host")
        .cloned()
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let port: u16 = args
        .get("port")
        .and_then(|v| v.parse().ok())
        .unwrap_or(19441);
    let mode = args
        .get("mode")
        .cloned()
        .unwrap_or_else(|| fail("--mode magic|version|tag|len|trunc required"));
    let mut stream = connect_retry(&host, port);
    // Read the server hello first so the server is up and past its first
    // send; probe tests only the client->server frame validation.
    let (tag, _hello) = recv_msg(&mut stream).unwrap_or_else(|e| fail(&format!("probe hello: {e}")));
    if tag != MSG_HELLO {
        fail("probe: expected hello");
    }
    let mut frame: Vec<u8> = Vec::new();
    match mode.as_str() {
        "magic" => frame.extend_from_slice(&[b'X', b'I', PROTOCOL_VERSION, MSG_OT_REQ, 0, 0, 0, 0]),
        "version" => frame.extend_from_slice(&[b'S', b'I', 99, MSG_OT_REQ, 0, 0, 0, 0]),
        "tag" => frame.extend_from_slice(&[b'S', b'I', PROTOCOL_VERSION, 0x7f, 0, 0, 0, 0]),
        "len" => frame.extend_from_slice(&[b'S', b'I', PROTOCOL_VERSION, MSG_OT_REQ, 0xff, 0xff, 0xff, 0xf0]),
        "trunc" => {
            frame.extend_from_slice(&[b'S', b'I', PROTOCOL_VERSION, MSG_OT_REQ, 0, 0, 0, 16]);
            frame.extend_from_slice(&[1, 2, 3]);
        }
        other => fail(&format!("unknown probe mode '{other}'")),
    }
    stream
        .write_all(&frame)
        .unwrap_or_else(|e| fail(&format!("probe write: {e}")));
    let _ = stream.flush();
    println!("sealed-client probe sent mode={mode} bytes={}", frame.len());
}
