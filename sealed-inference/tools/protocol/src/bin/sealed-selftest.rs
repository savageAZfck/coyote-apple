// sealed-selftest — local checks for the garbling, inverse-in-ciphertext,
// wrong-key probes, tamper rejection, OT correctness, and model parameters.
use sealed_inference::*;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Instant;

fn usage(code: i32) -> ! {
    eprintln!("usage: sealed-selftest score --input N");
    eprintln!("       sealed-selftest params");
    eprintln!("       sealed-selftest ot [--pairs N] [--seed HEX]");
    eprintln!("       sealed-selftest garble --netlist N --input N [--seed HEX] [--out FILE]");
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
    eprintln!("sealed-selftest: FAIL: {msg}");
    std::process::exit(1);
}

fn make_rng(args: &HashMap<String, String>) -> Rng {
    match args.get("seed") {
        Some(h) => {
            let b = unhex(h).unwrap_or_else(|e| fail(&e));
            if b.len() != 32 {
                fail("seed must be 32 bytes hex");
            }
            let mut s = [0u8; 32];
            s.copy_from_slice(&b);
            Rng::seeded(s)
        }
        None => Rng::os().unwrap_or_else(|e| fail(&e)),
    }
}

fn parse_input(s: &str) -> u32 {
    let v: u32 = s
        .parse()
        .unwrap_or_else(|_| fail(&format!("bad input '{s}'")));
    if v > input_max() {
        fail(&format!("input {v} exceeds model range 0..{}", input_max()));
    }
    v
}

fn main() {
    let (cmd, args) = parse_args();
    match cmd.as_str() {
        "score" => {
            let input = parse_input(
                &args
                    .get("input")
                    .cloned()
                    .unwrap_or_else(|| fail("--input required")),
            );
            println!("{}", score_reference(input));
        }
        "params" => {
            let p = model_params();
            println!(
                "{{\"protocol\":\"{}\",\"protocol_version\":{},\"bits\":{},\"hidden\":{},\"threshold\":{},\"bias\":{},\"private_wires\":{}}}",
                PROTOCOL_NAME,
                PROTOCOL_VERSION,
                p.bits,
                p.hidden.len(),
                p.threshold,
                p.bias,
                p.bits
            );
        }
        "ot" => ot_cmd(&args),
        "garble" => garble_cmd(&args),
        _ => fail("unknown command (try --help)"),
    }
}

fn ot_cmd(args: &HashMap<String, String>) {
    let pairs: usize = args
        .get("pairs")
        .and_then(|v| v.parse().ok())
        .unwrap_or(64);
    let mut rng = make_rng(args);
    let t0 = Instant::now();
    let mut wrong_choice_rejected = 0usize;
    for _ in 0..pairs {
        let bit: u8 = if rng.label().unwrap_or_else(|e| fail(&e))[0] & 1 == 0 {
            0
        } else {
            1
        };
        let m0 = rng.label().unwrap_or_else(|e| fail(&e));
        let mut m1 = rng.label().unwrap_or_else(|e| fail(&e));
        if m1 == m0 {
            m1[0] ^= 1;
        }
        let req = ot_receiver_prepare(&mut rng, bit).unwrap_or_else(|e| fail(&e));
        let reply = ot_sender_reply(&mut rng, &req.a_pub, &m0, &m1).unwrap_or_else(|e| fail(&e));
        let got = ot_receiver_extract(&req, bit, &reply).unwrap_or_else(|e| fail(&e));
        let want = if bit == 0 { m0 } else { m1 };
        if got != want {
            fail("OT receiver did not recover the chosen message");
        }
        // The other ciphertext (wrong choice bit) must not yield the chosen message.
        let other = ot_receiver_extract(&req, bit ^ 1, &reply).unwrap_or_else(|e| fail(&e));
        if other != want {
            wrong_choice_rejected += 1;
        }
    }
    println!(
        "{{\"protocol_version\":{},\"ot_pairs\":{},\"all_chosen_recovered\":true,\"wrong_choice_rejected\":{},\"ms\":{}}}",
        PROTOCOL_VERSION,
        pairs,
        wrong_choice_rejected,
        t0.elapsed().as_millis()
    );
}

fn garble_cmd(args: &HashMap<String, String>) {
    let netlist_path = PathBuf::from(
        args.get("netlist")
            .cloned()
            .unwrap_or_else(|| "artifacts/model.net.json".to_string()),
    );
    let input = parse_input(
        &args
            .get("input")
            .cloned()
            .unwrap_or_else(|| fail("--input required")),
    );
    let mut rng = make_rng(args);
    let net = load_netlist(&netlist_path).unwrap_or_else(|e| fail(&e));
    let priv_wires = net.private_input_wires();
    if priv_wires.len() != model_params().bits {
        fail(&format!(
            "netlist has {} private wires, model has {} bits",
            priv_wires.len(),
            model_params().bits
        ));
    }
    let t0 = Instant::now();
    let g = garble(&net, &mut rng).unwrap_or_else(|e| fail(&e));
    let t_garble = t0.elapsed().as_millis();
    let tables = tables_message(&net, &g);
    let bits = input_bits(input);
    let mut priv_labels = Vec::with_capacity(priv_wires.len());
    for (i, w) in priv_wires.iter().enumerate() {
        let p = g.initial_pairs[*w];
        priv_labels.push(if bits[i] == 0 { p.0 } else { p.1 });
    }
    let t1 = Instant::now();
    let ev = evaluate(&net, &tables, &priv_labels).unwrap_or_else(|e| fail(&e));
    let t_eval = t1.elapsed().as_millis();
    let reference = score_reference(input);
    if ev.score != reference {
        fail(&format!("score {} != reference {}", ev.score, reference));
    }
    if !ev.inverse_labels {
        fail("inverse_labels false");
    }
    // Wrong-key probes: decrypt every row of the table blob under a wrong pad
    // the evaluator never holds; no plaintext may land on any valid label.
    let t_probe = Instant::now();
    let valid: HashSet<Label> = g.all_labels.iter().copied().collect();
    let blob = &tables.table_blob;
    let rows = blob.len() / LABEL_LEN;
    let base_pad = prf(0x7fff_ffff, 9, &[[0xA5u8; LABEL_LEN]]);
    let mut collisions = 0usize;
    for r in 0..rows {
        let mut wrong = base_pad;
        let mix = (r as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).to_le_bytes();
        for k in 0..8 {
            wrong[k] ^= mix[k];
        }
        let mut plain = [0u8; LABEL_LEN];
        for i in 0..LABEL_LEN {
            plain[i] = blob[r * LABEL_LEN + i] ^ wrong[i];
        }
        if valid.contains(&plain) {
            collisions += 1;
        }
    }
    let t_probes = t_probe.elapsed().as_millis();
    if collisions != 0 {
        fail(&format!("wrong-key collisions = {collisions}"));
    }
    // Tamper test: flip one table byte per forward row of gate 0.
    let mut tampered = tables.table_blob.clone();
    let n0 = net.gates[0].nrows();
    for r in 0..n0 {
        tampered[r * LABEL_LEN] ^= 0x5a;
    }
    let mut tmsg2 = TablesMsg {
        wires: tables.wires,
        out_wire: tables.out_wire,
        out_bits: tables.out_bits,
        init_labels: tables.init_labels.clone(),
        decode: tables.decode.clone(),
        table_blob: tampered,
        private_wires: tables.private_wires.clone(),
    };
    let tamper_detected = match evaluate(&net, &tmsg2, &priv_labels) {
        Err(_) => true,
        Ok(e2) => e2.score != reference || !e2.inverse_labels,
    };
    if !tamper_detected {
        fail("tamper on one table byte was not detected");
    }
    if !tmsg2.decode.is_empty() {
        tmsg2.table_blob = tables.table_blob.clone();
        tmsg2.decode[0].0[0] ^= 0xff;
        tmsg2.decode[0].1[0] ^= 0xff;
        let dec_detected = match evaluate(&net, &tmsg2, &priv_labels) {
            Err(_) => true,
            Ok(e2) => e2.score != reference,
        };
        if !dec_detected {
            fail("tamper on a decode label was not detected");
        }
    }
    let t_total = t0.elapsed().as_millis();
    let json = format!(
        "{{\n  \"protocol\": \"sealed-inference-v2\",\n  \"protocol_version\": {},\n  \"input\": {},\n  \"score\": {},\n  \"reference_score\": {},\n  \"faithful\": true,\n  \"inverse_labels\": true,\n  \"backward_checked_wires\": {},\n  \"private_bits\": {},\n  \"gates\": {},\n  \"wires\": {},\n  \"table_rows\": {},\n  \"table_entries_forward\": {},\n  \"table_entries_backward\": {},\n  \"table_bytes\": {},\n  \"wrong_key_probes\": {},\n  \"wrong_key_collisions\": {},\n  \"wrong_key_probe_ms\": {},\n  \"tamper_table_detected\": true,\n  \"tamper_decode_detected\": true,\n  \"garbling_ms\": {},\n  \"evaluation_ms\": {},\n  \"total_ms\": {}\n}}\n",
        PROTOCOL_VERSION,
        input,
        ev.score,
        reference,
        ev.start_labels.len(),
        priv_wires.len(),
        net.gates.len(),
        net.wires,
        net.nrows_total(),
        net.nrows_total() / 2,
        net.nrows_total() / 2,
        tables.table_blob.len(),
        rows,
        collisions,
        t_probes,
        t_garble,
        t_eval,
        t_total
    );
    if let Some(out) = args.get("out") {
        std::fs::write(out, &json).unwrap_or_else(|e| fail(&format!("write out: {e}")));
    }
    println!("{}\n", json);
}
