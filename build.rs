//! build.rs — optional out-of-tree extern plugin hook.
//!
//! The default build has no plugin. A downstream application repo can set
//! `COYOTE_PLUGIN_SRC` to a Rust source file at build time. That file must
//! expose `pub fn bind_all(vm: &mut coyote::vm::Vm, source: Option<&std::path::Path>)`.
//! The engine never names any plugin; the application stays in its own repo.

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=COYOTE_PLUGIN_SRC");
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let dst = out.join("plugin.rs");
    if let Ok(src) = env::var("COYOTE_PLUGIN_SRC") {
        let src = src.trim();
        if !src.is_empty() {
            let abs = fs::canonicalize(src)
                .unwrap_or_else(|e| panic!("COYOTE_PLUGIN_SRC {src:?}: {e}"));
            let esc = abs
                .display()
                .to_string()
                .replace('\\', "\\\\")
                .replace('"', "\\\"");
            fs::write(
                &dst,
                format!("#[path = \"{esc}\"]\nmod ext;\npub use ext::*;\n"),
            )
            .expect("write plugin.rs");
            return;
        }
    }
    fs::write(
        &dst,
        "pub fn bind_all(_vm: &mut coyote::vm::Vm, _source: Option<&std::path::Path>) {}\n\
pub fn cli(_cmd: &str, _args: &[String]) -> Option<Result<(), String>> { None }\n",
    )
    .expect("write plugin.rs");
}
