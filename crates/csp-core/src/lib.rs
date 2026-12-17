//! Core format-agnostic abstractions for Computer Science Platform (CSP).

pub mod format;
pub mod json;
pub mod registry;
pub mod source;

pub use format::{ByteSpan, FormatDescriptor, FormatError, FormatModule, FunctionDescriptor, ValueType};
pub use json::{extract_json_string_field, parse_json, JsonValue};
pub use registry::FormatRegistry;
pub use source::{
    filetime_to_unix_ms, read_os_metadata_for_path, system_time_to_unix_ms, Artifact,
    FileMetadata, SourceKind,
};
