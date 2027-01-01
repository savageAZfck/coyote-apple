//! Non-macOS stub for [`super::ane_direct`].
//!
//! The real module talks to the macOS IOKit user client
//! `H1xANELoadBalancer` and IOSurface. Off macOS the handle exists and
//! every call fails with the platform constraint.

use std::ffi::c_void;

/// An open DirectPath user client — unavailable off macOS.
pub struct DirectClient;

impl DirectClient {
    /// Always fails off macOS.
    pub fn open(_program_handle: u64) -> Result<Self, String> {
        Err("ANE DirectPath requires macOS/IOSurface".into())
    }

    /// Always fails off macOS.
    pub fn eval(
        &self,
        _program_handle: u64,
        _proc: u64,
        _inputs: &[*mut c_void],
        _outputs: &[*mut c_void],
    ) -> Result<(), String> {
        Err("ANE DirectPath requires macOS/IOSurface".into())
    }
}
