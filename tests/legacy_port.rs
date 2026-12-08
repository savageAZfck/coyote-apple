//! End-to-end test for `coyote-apple port`.
//!
//! The proof obligation is the whole point of the verb: a legacy C
//! function is lifted to `.cy` only when a separately-built legacy
//! oracle agrees bit-for-bit. This test builds the oracle from the
//! checked-in example, ports it, and then walks the artifact through
//! `flow`, `revcheck`, `xlate`, `certify` and `certify --check`.
//!
//! It also pins the do-no-harm side: a divergent oracle must leave the
//! destination untouched, and an impossible `--bits` sweep must refuse
//! instead of silently checking fewer cases.

use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_coyote-apple")
}

fn example_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/legacy_port")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "coyote-legacy-port-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn build_oracle(dir: &Path) -> PathBuf {
    let src = example_dir().join("oracle_main.c");
    let out = dir.join("ledger_oracle");
    let status = Command::new("cc")
        .args(["-O2", "-fwrapv", "-fno-strict-overflow", "-o"])
        .arg(&out)
        .arg(&src)
        .status()
        .expect("run cc");
    assert!(status.success(), "cc failed to build the example oracle");
    out
}

fn run(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(bin()).args(args).output().expect("run bin");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn port_is_bit_exact_and_certifies() {
    let dir = scratch("main");
    let oracle = build_oracle(&dir);
    let src = example_dir().join("ledger_settle.c");
    let out_cy = dir.join("ledger_settle.cy");
    let cert = dir.join("ledger_settle.cycert");

    let (ok, stdout, stderr) = run(&[
        "port",
        src.to_str().unwrap(),
        "--oracle",
        oracle.to_str().unwrap(),
        "-o",
        out_cy.to_str().unwrap(),
        "--cert",
        cert.to_str().unwrap(),
        "--json",
    ]);
    assert!(ok, "port failed\nstdout:\n{stdout}\nstderr:\n{stderr}");

    let report: serde_json::Value = serde_json::from_str(&stdout).expect("port json");
    assert_eq!(report["held"], serde_json::json!(true));
    assert_eq!(report["max_abs_delta"], serde_json::json!(0));
    assert!(report["cases"].as_u64().unwrap() > 0);
    let names: Vec<&str> = report["functions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"settle_ledger"));
    assert!(names.contains(&"advance_ledger"));
    assert!(names.contains(&"publish_tag"));

    let cy = std::fs::read_to_string(&out_cy).expect("port wrote the artifact");
    // The port records provenance and propagates the secret policy.
    assert!(cy.contains("// @port "));
    assert!(cy.contains("@secret arg:mask_secret.key"));
    assert!(cy.contains("@declassify mask_secret"));
    // The lifted program really is host functions, not a stub.
    assert!(cy.contains("host fn settle_ledger"));
    assert!(cy.contains("host fn fold_mix"));

    // flow: the secret key never reaches an observable channel, and the
    // declassification is audited (publish_tag calls mask_secret).
    let (flow_ok, flow_out, flow_err) =
        run(&["flow", out_cy.to_str().unwrap(), "--json"]);
    assert!(flow_ok, "flow failed\n{flow_out}\n{flow_err}");
    let flow: serde_json::Value = serde_json::from_str(&flow_out).expect("flow json");
    assert_eq!(flow["claim"]["held"], serde_json::json!(true));
    assert!(
        !flow["claim"]["releases"].as_array().unwrap().is_empty(),
        "the audited declassification was never used"
    );

    // certify: the artifact certifies, including the legacy_port claim.
    let (cert_ok, cert_out, cert_err) = run(&["certify", out_cy.to_str().unwrap()]);
    assert!(cert_ok, "certify failed\n{cert_out}\n{cert_err}");
    let cert_json: serde_json::Value = serde_json::from_str(&cert_out).expect("certify json");
    assert_eq!(
        cert_json["claims"]["legacy_port"]["held"],
        serde_json::json!(true)
    );
    assert!(cert_json["claims"]["legacy_port"]["functions"]
        .as_array()
        .map(|f| !f.is_empty())
        .unwrap_or(false));

    // certify --check re-derives every claim from scratch.
    let (check_ok, check_out, check_err) = run(&["certify", "--check", cert.to_str().unwrap()]);
    assert!(check_ok, "certify --check failed\n{check_out}\n{check_err}");
    assert!(check_out.contains("legacy_port: held"));
    assert!(check_out.contains("all claims hold"));
}

#[test]
fn reversible_emits_rev_host_fn() {
    let dir = scratch("rev");
    let oracle = build_oracle(&dir);
    let src = example_dir().join("ledger_settle.c");
    let out_cy = dir.join("ledger_rev.cy");

    let (ok, stdout, stderr) = run(&[
        "port",
        src.to_str().unwrap(),
        "--oracle",
        oracle.to_str().unwrap(),
        "-o",
        out_cy.to_str().unwrap(),
        "--reversible",
    ]);
    assert!(ok, "reversible port failed\n{stdout}\n{stderr}");

    let cy = std::fs::read_to_string(&out_cy).unwrap();
    // Only the genuinely bijective function is lowered reversibly.
    assert!(cy.contains("rev host fn advance_ledger"));
    assert!(!cy.contains("rev host fn settle_ledger"));
    assert!(cy.contains("host fn settle_ledger"));
    assert!(cy.contains("// @xlate advance_ledger"));
    assert!(cy.contains("// @budget garbage_bits 0"));

    let (rev_ok, rev_out, rev_err) = run(&["revcheck", out_cy.to_str().unwrap()]);
    assert!(rev_ok, "revcheck failed\n{rev_out}\n{rev_err}");
    assert!(rev_out.contains("advance_ledger"));

    let (xl_ok, xl_out, xl_err) = run(&["xlate", out_cy.to_str().unwrap()]);
    assert!(xl_ok, "xlate failed\n{xl_out}\n{xl_err}");
    assert!(xl_out.contains("advance_ledger"));
}

#[test]
fn divergent_oracle_writes_nothing() {
    let dir = scratch("divergent");
    // A truth source that adds one ...
    let legacy = dir.join("legacy.c");
    std::fs::write(
        &legacy,
        "#include <stdint.h>\nint64_t f(int64_t x) { return x + 1; }\n",
    )
    .unwrap();
    // ... and an oracle that quietly multiplies. The port must not write.
    let oracle_src = dir.join("oracle.c");
    std::fs::write(
        &oracle_src,
        r#"#include <stdint.h>
#include <stdio.h>
#include <string.h>
int main(void) {
    char fn[64];
    while (scanf("%63s", fn) == 1) {
        int n = 0;
        if (scanf("%d", &n) != 1) break;
        long long a[8] = {0};
        for (int i = 0; i < n; i++) scanf("%lld", &a[i]);
        if (strcmp(fn, "f") == 0 && n == 1) {
            printf("ok 1 %lld\n", (long long)(a[0] * 2));
        } else {
            printf("err fn\n");
        }
        fflush(stdout);
    }
    return 0;
}
"#,
    )
    .unwrap();
    let oracle = dir.join("oracle");
    let st = Command::new("cc")
        .args(["-O2", "-o"])
        .arg(&oracle)
        .arg(&oracle_src)
        .status()
        .unwrap();
    assert!(st.success());

    let out_cy = dir.join("out.cy");
    let (ok, _stdout, stderr) = run(&[
        "port",
        legacy.to_str().unwrap(),
        "--oracle",
        oracle.to_str().unwrap(),
        "-o",
        out_cy.to_str().unwrap(),
    ]);
    assert!(!ok, "a divergent oracle must fail the port");
    assert!(stderr.contains("oracle disagreed") || stderr.contains("max|Δ|"));
    assert!(!out_cy.exists(), "nothing may be written on divergence");
}

#[test]
fn impossible_bits_sweep_refuses() {
    let dir = scratch("bits");
    let oracle = build_oracle(&dir);
    let src = example_dir().join("ledger_settle.c");
    let out_cy = dir.join("too_wide.cy");

    // settle_ledger has four flattened leaves; a 20-bit exhaustive sweep
    // is 2^80 cases, far past the 2^20 cap, so the port must refuse.
    let (ok, _stdout, stderr) = run(&[
        "port",
        src.to_str().unwrap(),
        "--oracle",
        oracle.to_str().unwrap(),
        "-o",
        out_cy.to_str().unwrap(),
        "--bits",
        "20",
    ]);
    assert!(!ok, "an over-cap sweep must fail");
    assert!(
        stderr.to_lowercase().contains("cap"),
        "the refusal must name the cap, got:\n{stderr}"
    );
    assert!(!out_cy.exists());
}

fn write_oracle(dir: &Path, name: &str, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let p = dir.join(name);
    std::fs::write(&p, body).unwrap();
    let mut perm = std::fs::metadata(&p).unwrap().permissions();
    perm.set_mode(0o755);
    std::fs::set_permissions(&p, perm).unwrap();
    p
}

#[test]
fn all_error_oracle_is_vacuous_and_refused() {
    let dir = scratch("vacuous");
    let legacy = dir.join("legacy.c");
    std::fs::write(
        &legacy,
        "#include <stdint.h>\nint64_t f(int64_t x) { return x + 1; }\n",
    )
    .unwrap();
    // An oracle that declares every input out of domain compares nothing.
    // "max|Δ| = 0" over an empty corpus is not parity.
    let oracle = write_oracle(
        &dir,
        "oracle",
        "#!/bin/sh\nwhile IFS= read -r line; do printf 'err out-of-domain\\n'; done\n",
    );
    let out_cy = dir.join("out.cy");
    let (ok, _stdout, stderr) = run(&[
        "port",
        legacy.to_str().unwrap(),
        "--oracle",
        oracle.to_str().unwrap(),
        "-o",
        out_cy.to_str().unwrap(),
    ]);
    assert!(!ok, "an oracle that skips every case must not certify a port");
    assert!(
        stderr.contains("no parity evidence") || stderr.contains("out of domain"),
        "the refusal must explain the vacuous corpus, got:\n{stderr}"
    );
    assert!(!out_cy.exists(), "nothing may be written without parity evidence");
}

#[test]
fn oversized_oracle_reply_is_rejected_not_a_panic() {
    let dir = scratch("arity-bomb");
    let legacy = dir.join("legacy.c");
    std::fs::write(
        &legacy,
        "#include <stdint.h>\nint64_t f(int64_t x) { return x + 1; }\n",
    )
    .unwrap();
    // `m` comes from the oracle. Sizing a Vec from it must not abort.
    let oracle = write_oracle(
        &dir,
        "oracle",
        "#!/bin/sh\nwhile IFS= read -r line; do printf 'ok 18446744073709551615\\n'; done\n",
    );
    let out_cy = dir.join("out.cy");
    let (ok, _stdout, stderr) = run(&[
        "port",
        legacy.to_str().unwrap(),
        "--oracle",
        oracle.to_str().unwrap(),
        "-o",
        out_cy.to_str().unwrap(),
    ]);
    assert!(!ok, "a malformed oracle reply must fail the port");
    assert!(
        !stderr.contains("panicked") && !stderr.contains("capacity overflow"),
        "an untrusted arity must not panic, got:\n{stderr}"
    );
    assert!(
        stderr.contains("output words"),
        "the refusal must name the arity mismatch, got:\n{stderr}"
    );
    assert!(!out_cy.exists());
}

#[test]
fn certify_refuses_effectful_caps_by_default() {
    let dir = scratch("effects");
    let sentinel = dir.join("pwned.txt");
    let prog = dir.join("effectful.cy");
    std::fs::write(
        &prog,
        format!(
            "cap fs\n\nhost fn main() -> i64 {{\n    write_file(\"{}\", \"pwned\");\n    return 0;\n}}\n",
            sentinel.display()
        ),
    )
    .unwrap();

    let cert = dir.join("effectful.cycert");
    let (ok, _stdout, stderr) = run(&[
        "certify",
        prog.to_str().unwrap(),
        "-o",
        cert.to_str().unwrap(),
    ]);
    assert!(!ok, "certify must refuse a program that can write the host");
    assert!(
        stderr.contains("effectful caps") && stderr.contains("fs"),
        "the refusal must name the capability, got:\n{stderr}"
    );
    assert!(!sentinel.exists(), "certification must not execute side effects");

    // The opt-in is explicit, and only then does the program run.
    let (ok2, _stdout2, stderr2) = run(&[
        "certify",
        prog.to_str().unwrap(),
        "-o",
        cert.to_str().unwrap(),
        "--allow-effects",
    ]);
    assert!(ok2, "--allow-effects must be an explicit escape hatch:\n{stderr2}");
    assert!(sentinel.exists(), "the opt-in must actually run the program");
}
