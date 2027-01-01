//! Non-macOS stub for [`super::espresso`].
//!
//! The real module drives Apple's private `aned`/Espresso path through
//! Objective-C and IOSurface. Off macOS the same public surface exists
//! so cross-target builds keep compiling; every entry point fails with
//! an explicit platform error.

use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::AtomicUsize;

/// Live IOSurface count on macOS; always zero off macOS.
pub static LIVE_SURFACES: AtomicUsize = AtomicUsize::new(0);

/// Errors from loading or driving an Espresso program.
#[derive(Debug)]
pub enum EspError {
    /// The private framework could not be loaded.
    FrameworkLoad,
    /// An Objective-C class was not registered.
    MissingClass(&'static str),
    /// A selector failed to resolve.
    MissingSel(&'static str),
    /// Any other failure with a message.
    Msg(String),
}

impl std::fmt::Display for EspError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EspError::FrameworkLoad => write!(f, "framework dlopen failed"),
            EspError::MissingClass(c) => write!(f, "ObjC class {c} not registered"),
            EspError::MissingSel(s) => write!(f, "symbol {s} failed to resolve"),
            EspError::Msg(s) => write!(f, "{s}"),
        }
    }
}
impl std::error::Error for EspError {}

/// Per-symbol tensor layout as `aned` reports it.
#[derive(Clone, Debug, Default)]
pub struct TensorDesc {
    /// Symbol name from the package `.net`.
    pub name: String,
    /// Element type string.
    pub ty: String,
    /// Batches.
    pub n: u64,
    /// Channels.
    pub k: u64,
    /// Height.
    pub h: u64,
    /// Width.
    pub w: u64,
    /// Bytes per channel plane.
    pub plane_stride: u64,
    /// Bytes per row.
    pub row_stride: u64,
    /// Bytes per batch.
    pub batch_stride: u64,
    /// Bytes per depth step.
    pub depth_stride: u64,
    /// Element size in bytes.
    pub elem: u64,
}

impl TensorDesc {
    /// Byte offset of element `(b, c, h, w)`.
    pub fn offset(&self, b: u64, d: u64, c: u64, h: u64, w: u64) -> usize {
        (b * self.batch_stride
            + d * self.depth_stride
            + c * self.plane_stride
            + h * self.row_stride
            + w * self.elem) as usize
    }

    /// Total bytes the IOSurface needs.
    pub fn bytes(&self) -> usize {
        let span = self
            .batch_stride
            .max(self.depth_stride * self.n.max(1))
            .max(self.plane_stride * self.k.max(1))
            .max(self.row_stride * self.h.max(1))
            .max(self.elem * self.w.max(1));
        (span.max(16384)) as usize
    }
}

/// A precompiled Espresso package — unavailable off macOS.
pub struct EspressoProgram {
    /// Per-symbol input layouts.
    pub input_descs: Vec<TensorDesc>,
    /// Per-symbol output layouts.
    pub output_descs: Vec<TensorDesc>,
    /// Procedure name → procedureIndex map.
    pub procedures: Vec<(String, u64)>,
    /// `numInputs` as `aned` reported from the hwx.
    pub num_inputs: u64,
    /// `numOutputs` as `aned` reported from the hwx.
    pub num_outputs: u64,
    /// `aned`'s program handle.
    pub program_handle: u64,
    bufs: Vec<Vec<u8>>,
}

fn unsupported<T>() -> Result<T, EspError> {
    Err(EspError::Msg(
        "mil_infer espresso requires macOS/Apple Neural Engine".into(),
    ))
}

impl EspressoProgram {
    /// Always fails off macOS.
    pub fn load(_dir: &Path) -> Result<Self, EspError> {
        unsupported()
    }

    /// Always fails off macOS.
    pub fn load_precompiled(_hwx: &Path, _extra: &[(&str, u64)]) -> Result<Self, EspError> {
        unsupported()
    }

    /// Input surface bytes — empty off macOS.
    pub fn input_mut(&mut self, i: usize) -> &mut [u8] {
        self.bufs.get_mut(i).map(Vec::as_mut_slice).unwrap_or(&mut [])
    }

    /// Read-only input surface bytes — empty off macOS.
    pub fn input_bytes(&self, i: usize) -> &[u8] {
        self.bufs.get(i).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Output surface aliasing is a no-op off macOS.
    pub fn alias_out_to_in(&mut self, _o: usize, _i: usize) {}

    /// Output surface aliasing is a no-op off macOS.
    pub fn alias_out_to_out(&mut self, _o: usize, _i: usize) {}

    /// Raw IOSurface handle — null off macOS.
    pub fn input_surf(&self, _i: usize) -> *mut c_void {
        std::ptr::null_mut()
    }

    /// Raw IOSurface handle — null off macOS.
    pub fn output_surf(&self, _o: usize) -> *mut c_void {
        std::ptr::null_mut()
    }

    /// Always fails off macOS.
    pub fn adopt_input(&mut self, _i: usize, _foreign: *mut c_void) -> Result<(), EspError> {
        unsupported()
    }

    /// Always fails off macOS.
    pub fn adopt_output(&mut self, _o: usize, _foreign: *mut c_void) -> Result<(), EspError> {
        unsupported()
    }

    /// Output surface bytes — empty off macOS.
    pub fn output(&self, i: usize) -> &[u8] {
        self.bufs.get(i).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Surface index of input symbol `name`.
    pub fn input_named(&self, name: &str) -> Option<usize> {
        self.input_descs.iter().position(|d| d.name == name)
    }

    /// Surface index of output symbol `name`.
    pub fn output_named(&self, name: &str) -> Option<usize> {
        self.output_descs.iter().position(|d| d.name == name)
    }

    /// Always fails off macOS.
    pub fn eval_proc(&self, _proc: u64) -> Result<(), EspError> {
        unsupported()
    }

    /// Always fails off macOS.
    pub fn eval(&self) -> Result<(), EspError> {
        unsupported()
    }
}

unsafe impl Send for EspressoProgram {}
unsafe impl Sync for EspressoProgram {}
