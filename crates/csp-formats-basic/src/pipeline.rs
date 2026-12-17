//! Composable typed function pipeline specs and evaluation.

use csp_core::{Artifact, FormatError, JsonValue};

use crate::ascii::{eval_ascii, AsciiProjection};
use crate::csv::{eval_csv, CsvProjection};
use crate::metadata::{eval_metadata, MetadataProjection};
use crate::numeral::RadixConfig;
use crate::raw::{eval_bytes, BytesProjection};
use crate::unicode::{eval_unicode, UnicodeEncoding, UnicodeProjection};

/// Output of a scalar (`u8` / `u32` / `u64`) -> `View` function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedScalar {
    pub kind: &'static str,
    pub text: String,
    pub codepoint: u32,
    pub is_control: bool,
}

/// Specification for any scalar (`u8` / `u32` / `u64`) -> `View` function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScalarViewSpec {
    Radix(RadixConfig),
    Font { show_controls: bool },
}

impl ScalarViewSpec {
    /// Parses a [`ScalarViewSpec`] from a JSON object (`{"fn": "radix" | "font", ...}`).
    pub fn from_json(val: &JsonValue) -> Result<Self, FormatError> {
        let fn_name = val
            .get("fn")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| FormatError("Scalar spec requires string field `fn`.".into()))?;

        match fn_name {
            "radix" => {
                let symbols_str = val
                    .get("symbols")
                    .and_then(JsonValue::as_str)
                    .unwrap_or("0123456789ABCDEF");
                let truncate = val
                    .get("truncate")
                    .and_then(JsonValue::as_bool)
                    .unwrap_or(false);
                let cfg = RadixConfig::new(symbols_str.chars(), truncate)?;
                Ok(Self::Radix(cfg))
            }
            "font" => {
                let show_controls = val
                    .get("show_controls")
                    .and_then(JsonValue::as_bool)
                    .unwrap_or(true);
                Ok(Self::Font { show_controls })
            }
            other => Err(FormatError(format!(
                "Unsupported scalar view function `{other}` (expected `radix` or `font`)."
            ))),
        }
    }

    /// Returns `"radix"` or `"font"`.
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::Radix(_) => "radix",
            Self::Font { .. } => "font",
        }
    }

    /// Renders a scalar value (`u8` or `u32` promoted to `u32`) given `max_value` for padding.
    pub fn render_scalar(&self, value: u32, max_value: u64) -> RenderedScalar {
        match self {
            Self::Radix(cfg) => RenderedScalar {
                kind: "radix",
                text: cfg.format_value(u64::from(value), max_value),
                codepoint: value,
                is_control: false,
            },
            Self::Font { show_controls } => {
                let ch = char::from_u32(value).unwrap_or('\u{FFFD}');
                let is_control = *show_controls && (ch.is_control() || value == 0x7F);
                RenderedScalar {
                    kind: "font",
                    text: ch.to_string(),
                    codepoint: value,
                    is_control,
                }
            }
        }
    }
}

/// Top-level specification accepted by `POST /api/inspect` (`metadata` or `content(view)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootViewSpec {
    Metadata,
    Content(ByteViewSpec),
}

impl RootViewSpec {
    /// Parses a [`RootViewSpec`] from JSON (`{"fn": "metadata"}` or `{"fn": "content", "view": ...}`).
    pub fn from_json(val: &JsonValue) -> Result<Self, FormatError> {
        let fn_name = val
            .get("fn")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| FormatError("Root spec requires string field `fn`.".into()))?;

        match fn_name {
            "metadata" => Ok(Self::Metadata),
            "content" => {
                let inner = match val.get("view") {
                    Some(v) => ByteViewSpec::from_json(v)?,
                    None => ByteViewSpec::default(),
                };
                Ok(Self::Content(inner))
            }
            other => Err(FormatError(format!(
                "Root view spec requires `fn` to be `content` or `metadata`, got `{other}`."
            ))),
        }
    }
}

/// Specification for any `&[u8] -> View` function (supports arbitrary nesting depth).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ByteViewSpec {
    Bytes {
        item: ScalarViewSpec,
        columns: Option<usize>,
        limit: usize,
    },
    Ascii {
        show: ScalarViewSpec,
        invalid: ScalarViewSpec,
        limit: usize,
    },
    Unicode {
        encoding: UnicodeEncoding,
        show: ScalarViewSpec,
        invalid: Box<ByteViewSpec>,
        limit: usize,
    },
    Csv {
        column_separator: Vec<u8>,
        row_separator: Vec<u8>,
        cells: Box<ByteViewSpec>,
        limit_rows: usize,
    },
}

impl Default for ByteViewSpec {
    fn default() -> Self {
        Self::Bytes {
            item: ScalarViewSpec::Radix(RadixConfig::hex(false)),
            columns: Some(16),
            limit: 65_536,
        }
    }
}

impl ByteViewSpec {
    /// Parses a [`ByteViewSpec`] recursively from JSON with no artificial nesting cap.
    pub fn from_json(val: &JsonValue) -> Result<Self, FormatError> {
        let fn_name = val
            .get("fn")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| FormatError("Byte view spec requires string field `fn`.".into()))?;

        match fn_name {
            "bytes" | "raw" => {
                let item = match val.get("item") {
                    Some(v) => ScalarViewSpec::from_json(v)?,
                    None => ScalarViewSpec::Radix(RadixConfig::hex(false)),
                };
                let columns = match val.get("columns") {
                    None | Some(JsonValue::Null) => None,
                    Some(v) => {
                        let c = v.as_usize().ok_or_else(|| {
                            FormatError("`bytes.columns` must be null or a positive integer.".into())
                        })?;
                        Some(c.clamp(1, 64))
                    }
                };
                let limit = val
                    .get("limit")
                    .and_then(JsonValue::as_usize)
                    .unwrap_or(65_536)
                    .clamp(1, 65_536);
                Ok(Self::Bytes {
                    item,
                    columns,
                    limit,
                })
            }
            "ascii" => {
                let show = match val.get("show") {
                    Some(v) => ScalarViewSpec::from_json(v)?,
                    None => ScalarViewSpec::Font {
                        show_controls: true,
                    },
                };
                let invalid = match val.get("invalid") {
                    Some(v) => ScalarViewSpec::from_json(v)?,
                    None => ScalarViewSpec::Radix(RadixConfig::hex(false)),
                };
                let limit = val
                    .get("limit")
                    .and_then(JsonValue::as_usize)
                    .unwrap_or(65_536)
                    .clamp(1, 65_536);
                Ok(Self::Ascii {
                    show,
                    invalid,
                    limit,
                })
            }
            "unicode" => {
                let enc_str = val
                    .get("encoding")
                    .and_then(JsonValue::as_str)
                    .unwrap_or("utf8");
                let encoding = UnicodeEncoding::parse(enc_str)?;
                let show = match val.get("show") {
                    Some(v) => ScalarViewSpec::from_json(v)?,
                    None => ScalarViewSpec::Font {
                        show_controls: true,
                    },
                };
                let invalid = match val.get("invalid") {
                    Some(v) => Self::from_json(v)?,
                    None => Self::Bytes {
                        item: ScalarViewSpec::Radix(RadixConfig::hex(false)),
                        columns: None,
                        limit: 4096,
                    },
                };
                let limit = val
                    .get("limit")
                    .and_then(JsonValue::as_usize)
                    .unwrap_or(65_536)
                    .clamp(1, 131_072);
                Ok(Self::Unicode {
                    encoding,
                    show,
                    invalid: Box::new(invalid),
                    limit,
                })
            }
            "csv" => {
                let col_sep = val
                    .get("column")
                    .and_then(JsonValue::as_str)
                    .unwrap_or(",")
                    .as_bytes()
                    .to_vec();
                let row_sep = val
                    .get("row")
                    .and_then(JsonValue::as_str)
                    .unwrap_or("\n")
                    .as_bytes()
                    .to_vec();
                if col_sep.is_empty() {
                    return Err(FormatError("Column separator cannot be empty.".into()));
                }
                if row_sep.is_empty() {
                    return Err(FormatError("Row separator cannot be empty.".into()));
                }
                let cells = match val.get("cells") {
                    Some(v) => Self::from_json(v)?,
                    None => Self::Unicode {
                        encoding: UnicodeEncoding::Utf8,
                        show: ScalarViewSpec::Font {
                            show_controls: true,
                        },
                        invalid: Box::new(Self::Bytes {
                            item: ScalarViewSpec::Radix(RadixConfig::hex(false)),
                            columns: None,
                            limit: 4096,
                        }),
                        limit: 65_536,
                    },
                };
                let limit_rows = val
                    .get("limit_rows")
                    .and_then(JsonValue::as_usize)
                    .unwrap_or(1000)
                    .clamp(1, 2000);
                Ok(Self::Csv {
                    column_separator: col_sep,
                    row_separator: row_sep,
                    cells: Box::new(cells),
                    limit_rows,
                })
            }
            other => Err(FormatError(format!(
                "Unsupported byte view function `{other}`."
            ))),
        }
    }
}

/// Evaluated projection tree returned by [`evaluate_artifact`] or [`evaluate_view`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewNode {
    Metadata(MetadataProjection),
    Bytes(BytesProjection),
    Ascii(AsciiProjection),
    Unicode(UnicodeProjection),
    Csv(CsvProjection),
}

impl ViewNode {
    /// Serializes this evaluated view node to JSON.
    pub fn to_json(&self) -> JsonValue {
        match self {
            Self::Metadata(p) => p.to_json(),
            Self::Bytes(p) => p.to_json(),
            Self::Ascii(p) => p.to_json(),
            Self::Unicode(p) => p.to_json(),
            Self::Csv(p) => p.to_json(),
        }
    }
}

/// Evaluates any [`RootViewSpec`] against an [`Artifact`].
pub fn evaluate_artifact(artifact: &Artifact, spec: &RootViewSpec) -> Result<ViewNode, FormatError> {
    match spec {
        RootViewSpec::Metadata => Ok(ViewNode::Metadata(eval_metadata(artifact))),
        RootViewSpec::Content(byte_spec) => evaluate_view(&artifact.bytes, 0, byte_spec),
    }
}

/// Evaluates any [`ByteViewSpec`] on `bytes` starting at absolute artifact byte `base_offset`.
pub fn evaluate_view(
    bytes: &[u8],
    base_offset: usize,
    spec: &ByteViewSpec,
) -> Result<ViewNode, FormatError> {
    match spec {
        ByteViewSpec::Bytes {
            item,
            columns,
            limit,
        } => Ok(ViewNode::Bytes(eval_bytes(
            bytes,
            base_offset,
            item,
            *columns,
            *limit,
        ))),
        ByteViewSpec::Ascii {
            show,
            invalid,
            limit,
        } => Ok(ViewNode::Ascii(eval_ascii(
            bytes,
            base_offset,
            show,
            invalid,
            *limit,
        ))),
        ByteViewSpec::Unicode {
            encoding,
            show,
            invalid,
            limit,
        } => Ok(ViewNode::Unicode(eval_unicode(
            bytes,
            base_offset,
            *encoding,
            show,
            invalid,
            *limit,
        )?)),
        ByteViewSpec::Csv {
            column_separator,
            row_separator,
            cells,
            limit_rows,
        } => Ok(ViewNode::Csv(eval_csv(
            bytes,
            base_offset,
            column_separator,
            row_separator,
            cells,
            *limit_rows,
        )?)),
    }
}
