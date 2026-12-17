//! Format module contracts, typed function descriptors, and byte-span provenance types.

use std::fmt;

/// Half-open byte range `[start, end)` within an [`crate::Artifact`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ByteSpan {
    pub start: usize,
    pub end: usize,
}

impl ByteSpan {
    /// Creates a new byte span.
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Returns the number of bytes covered by this span.
    pub const fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns `true` if `start >= end`.
    pub const fn is_empty(&self) -> bool {
        self.end <= self.start
    }
}

/// Static value types used to compose functions across installed modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueType {
    Artifact,
    Bytes,
    U8,
    U32,
    U64,
    View,
}

impl ValueType {
    /// Returns the human-readable type signature string.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Artifact => "Artifact",
            Self::Bytes => "&[u8]",
            Self::U8 => "u8",
            Self::U32 => "u32",
            Self::U64 => "u64",
            Self::View => "View",
        }
    }
}

/// Metadata describing a typed composable function exported by a [`FormatModule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDescriptor {
    pub id: &'static str,
    pub module_id: &'static str,
    pub name: &'static str,
    pub input_type: ValueType,
    pub output_type: ValueType,
    pub summary: &'static str,
}

/// Metadata describing a registered format inspector/module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatDescriptor {
    pub id: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub category: &'static str,
}

/// Error returned when configuring or interpreting a format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError(pub String);

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FormatError {}

/// Common trait implemented by all pluggable CSP format modules.
pub trait FormatModule: Send + Sync {
    /// Returns static descriptor metadata for this format module.
    fn descriptor(&self) -> FormatDescriptor;

    /// Returns typed composable functions exported by this module.
    fn functions(&self) -> &'static [FunctionDescriptor] {
        &[]
    }
}
