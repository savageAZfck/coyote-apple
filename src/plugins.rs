//! plugins.rs — optional out-of-tree extern plugin hook.
//!
//! No application code lives in this repo. Set `COYOTE_PLUGIN_SRC` to a
//! Rust file at build time; `build.rs` makes it available here as a module
//! with `bind_all(vm, source)`. Without the env var, `bind_all` is a no-op.

include!(concat!(env!("OUT_DIR"), "/plugin.rs"));
