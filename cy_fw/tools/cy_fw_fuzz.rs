//! cy_fw_fuzz — fail-closed launcher for the slice fuzzer (tools/cy_fw_fuzz.py).
//! Enforces that --deny-read (default <root>/ground_truth) is unreadable, then
//! forwards all arguments to the Python slice fuzzer.
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut root = PathBuf::from(".");
    let mut deny: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--root" && i + 1 < args.len() { root = PathBuf::from(&args[i + 1]); i += 2; continue; }
        if args[i] == "--deny-read" && i + 1 < args.len() { deny = Some(args[i + 1].clone()); i += 2; continue; }
        i += 1;
    }
    let deny_path = deny.unwrap_or_else(|| root.join("ground_truth").to_string_lossy().to_string());
    if fs::read_dir(&deny_path).is_ok() {
        eprintln!("✗ cy_fw_fuzz: --deny-read target is readable: {deny_path}");
        std::process::exit(1);
    }
    eprintln!("cy_fw_fuzz: deny-read enforced (unreadable: {deny_path})");
    let script = root.join("tools").join("cy_fw_fuzz.py");
    let st = Command::new("python3").arg(&script).args(&args).status();
    match st {
        Ok(s) => std::process::exit(s.code().unwrap_or(1)),
        Err(e) => { eprintln!("✗ cy_fw_fuzz: failed to launch python3 {script:?}: {e}"); std::process::exit(1); }
    }
}
