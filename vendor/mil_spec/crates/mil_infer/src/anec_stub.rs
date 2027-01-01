//! Non-macOS stub for [`super::anec`].
//!
//! The real module drives Apple's private `ANECompiler.framework`.
//! Off macOS the public types stay available and every call reports
//! the platform constraint.

use std::path::{Path, PathBuf};

/// All ANE target architectures accepted by the compiler.
pub const ARCHES: &[&str] = &[
    "h11", "h12", "h13", "h13g", "h14", "h14g", "h14c", "h15", "h15g", "h15c", "h16", "h16g",
    "h16c", "h16s", "h17", "h17a", "h17c", "h17d", "h17g", "h17s", "h18", "h18g", "h19",
];

/// Errors opening or driving the compiler.
#[derive(Debug)]
pub enum AnecError {
    /// `dlopen` failed.
    LoadFailed,
    /// A required export is missing.
    MissingSymbol(&'static str),
    /// The mil path has no parent dir / file name.
    BadPath(PathBuf),
}

impl std::fmt::Display for AnecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnecError::LoadFailed => write!(f, "ANECompiler.framework failed to load"),
            AnecError::MissingSymbol(s) => write!(f, "missing export {s}"),
            AnecError::BadPath(p) => write!(f, "no dir/name split for {}", p.display()),
        }
    }
}
impl std::error::Error for AnecError {}

/// Structured verdict from a validate / compile call.
pub struct Verdict {
    /// Raw return code of the entry point.
    pub rc: i64,
    /// Callback status.
    pub status: u64,
    /// Error strings.
    pub errors: Vec<String>,
    /// Model DRAM estimate when planned.
    pub dram_usage: Option<u64>,
    /// Full result dictionary.
    pub detail: String,
    /// Mach-O path written by a compile call, if any.
    pub artifact: Option<PathBuf>,
}

/// A loaded `ANECompiler.framework` handle — unavailable off macOS.
pub struct Anec;

impl Anec {
    /// Always fails off macOS.
    pub fn open() -> Result<Self, AnecError> {
        Err(AnecError::LoadFailed)
    }

    /// Always fails off macOS.
    pub fn validate(&self, _mil: &Path, _arch: &str) -> Result<Verdict, AnecError> {
        Err(AnecError::LoadFailed)
    }

    /// Always fails off macOS.
    pub fn compile(&self, _mil: &Path, _out_dir: &Path, _arch: &str) -> Result<Verdict, AnecError> {
        Err(AnecError::LoadFailed)
    }
}
