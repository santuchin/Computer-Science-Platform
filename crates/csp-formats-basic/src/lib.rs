//! Composable basic format modules (`file`, `numeral`, `bytes`, `ascii`, `unicode`, `csv`) for Data Environment.

pub mod ascii;
pub mod csv;
pub mod metadata;
pub mod numeral;
pub mod pipeline;
pub mod raw;
pub mod unicode;

use csp_core::FormatRegistry;

pub use ascii::{eval_ascii, AsciiFormatModule, AsciiItem, AsciiProjection};
pub use csv::{eval_csv, CsvCell, CsvFormatModule, CsvProjection, CsvRow};
pub use metadata::{eval_metadata, FileFormatModule, MetadataField, MetadataProjection};
pub use numeral::{NumeralFormatModule, RadixConfig};
pub use pipeline::{
    evaluate_artifact, evaluate_view, ByteViewSpec, RenderedScalar, RootViewSpec, ScalarViewSpec,
    ViewNode,
};
pub use raw::{eval_bytes, ByteItem, BytesFormatModule, BytesProjection};
pub use unicode::{
    eval_unicode, UnicodeEncoding, UnicodeFormatModule, UnicodeItem, UnicodeProjection,
};

/// Registers all basic composable format modules into a [`FormatRegistry`].
pub fn register_basic_formats(registry: &mut FormatRegistry) {
    registry.register(FileFormatModule);
    registry.register(NumeralFormatModule);
    registry.register(BytesFormatModule);
    registry.register(AsciiFormatModule);
    registry.register(UnicodeFormatModule);
    registry.register(CsvFormatModule);
}
