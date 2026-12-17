//! Unicode inspector module (`unicode`) — UTF-8 active now, UTF-16/UTF-32 planned.
//!
//! Exports `unicode(encoding, show, invalid) : &[u8] -> View` and `font() : u32 -> View`.

use csp_core::{
    ByteSpan, FormatDescriptor, FormatError, FormatModule, FunctionDescriptor, JsonValue, ValueType,
};

use crate::pipeline::{evaluate_view, ByteViewSpec, ScalarViewSpec, ViewNode};

const MAX_RETURNED_ITEMS: usize = 16_384;

/// Supported and planned Unicode transformation formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnicodeEncoding {
    Utf8,
    Utf16Le,
    Utf16Be,
    Utf32Le,
    Utf32Be,
}

impl UnicodeEncoding {
    /// Parses a Unicode encoding identifier.
    pub fn parse(s: &str) -> Result<Self, FormatError> {
        match s.trim().to_ascii_lowercase().as_str() {
            "utf8" | "utf-8" => Ok(Self::Utf8),
            "utf16le" | "utf-16le" | "utf16-le" => Ok(Self::Utf16Le),
            "utf16be" | "utf-16be" | "utf16-be" => Ok(Self::Utf16Be),
            "utf32le" | "utf-32le" | "utf32-le" => Ok(Self::Utf32Le),
            "utf32be" | "utf-32be" | "utf32-be" => Ok(Self::Utf32Be),
            other => Err(FormatError(format!("Unsupported Unicode encoding: {other}"))),
        }
    }

    /// Canonical identifier string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Utf8 => "utf8",
            Self::Utf16Le => "utf16le",
            Self::Utf16Be => "utf16be",
            Self::Utf32Le => "utf32le",
            Self::Utf32Be => "utf32be",
        }
    }

    /// Human-readable label.
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf16Le => "UTF-16 LE",
            Self::Utf16Be => "UTF-16 BE",
            Self::Utf32Le => "UTF-32 LE",
            Self::Utf32Be => "UTF-32 BE",
        }
    }

    /// Returns `true` if implemented in Prototype #0.
    pub fn is_implemented(&self) -> bool {
        matches!(self, Self::Utf8)
    }
}

/// Single decoded scalar or invalid byte subsequence in a Unicode projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnicodeItem {
    pub valid: bool,
    pub scalar: Option<u32>,
    pub kind: &'static str,
    pub text: String,
    pub is_control: bool,
    pub span: ByteSpan,
    pub invalid_view: Option<Box<ViewNode>>,
}

/// Result of evaluating a byte slice as Unicode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnicodeProjection {
    Active {
        encoding: UnicodeEncoding,
        total_bytes: usize,
        is_valid_utf8: bool,
        has_bom: bool,
        codepoint_count: usize,
        invalid_count: usize,
        show_kind: &'static str,
        truncated: bool,
        items: Vec<UnicodeItem>,
    },
    Planned {
        encoding: UnicodeEncoding,
        message: String,
    },
}

impl UnicodeProjection {
    /// Serializes this projection to JSON.
    pub fn to_json(&self) -> JsonValue {
        match self {
            Self::Planned { encoding, message } => JsonValue::Object(vec![
                ("fn".into(), JsonValue::Str("unicode".into())),
                ("status".into(), JsonValue::Str("planned".into())),
                ("encoding".into(), JsonValue::Str(encoding.as_str().into())),
                (
                    "encoding_name".into(),
                    JsonValue::Str(encoding.display_name().into()),
                ),
                ("message".into(), JsonValue::Str(message.clone())),
            ]),
            Self::Active {
                encoding,
                total_bytes,
                is_valid_utf8,
                has_bom,
                codepoint_count,
                invalid_count,
                show_kind,
                truncated,
                items,
            } => {
                let items_json = items
                    .iter()
                    .map(|item| {
                        let mut fields = vec![
                            ("valid".into(), JsonValue::Bool(item.valid)),
                            ("kind".into(), JsonValue::Str(item.kind.into())),
                            ("text".into(), JsonValue::Str(item.text.clone())),
                            ("control".into(), JsonValue::Bool(item.is_control)),
                            ("byte_start".into(), JsonValue::UInt(item.span.start as u64)),
                            ("byte_end".into(), JsonValue::UInt(item.span.end as u64)),
                        ];
                        if let Some(cp) = item.scalar {
                            fields.push(("scalar".into(), JsonValue::UInt(u64::from(cp))));
                        }
                        if let Some(inv_view) = &item.invalid_view {
                            fields.push(("invalid_view".into(), inv_view.to_json()));
                        }
                        JsonValue::Object(fields)
                    })
                    .collect();

                JsonValue::Object(vec![
                    ("fn".into(), JsonValue::Str("unicode".into())),
                    ("status".into(), JsonValue::Str("ok".into())),
                    ("encoding".into(), JsonValue::Str(encoding.as_str().into())),
                    (
                        "encoding_name".into(),
                        JsonValue::Str(encoding.display_name().into()),
                    ),
                    ("total_bytes".into(), JsonValue::UInt(*total_bytes as u64)),
                    ("is_valid_utf8".into(), JsonValue::Bool(*is_valid_utf8)),
                    ("has_bom".into(), JsonValue::Bool(*has_bom)),
                    (
                        "codepoint_count".into(),
                        JsonValue::UInt(*codepoint_count as u64),
                    ),
                    ("invalid_count".into(), JsonValue::UInt(*invalid_count as u64)),
                    ("show_kind".into(), JsonValue::Str((*show_kind).into())),
                    ("truncated".into(), JsonValue::Bool(*truncated)),
                    ("items".into(), JsonValue::Array(items_json)),
                ])
            }
        }
    }
}

/// Evaluates `bytes` under `encoding`, rendering valid scalars via `show` (`u32 -> View`)
/// and invalid byte sequences via `invalid` (`&[u8] -> View`).
pub fn eval_unicode(
    bytes: &[u8],
    base_offset: usize,
    encoding: UnicodeEncoding,
    show: &ScalarViewSpec,
    invalid: &ByteViewSpec,
    limit: usize,
) -> Result<UnicodeProjection, FormatError> {
    if !encoding.is_implemented() {
        return Ok(UnicodeProjection::Planned {
            encoding,
            message: format!(
                "{} decoding is planned for a future iteration; UTF-8 is currently active.",
                encoding.display_name()
            ),
        });
    }

    let total_bytes = bytes.len();
    let has_bom = bytes.starts_with(&[0xEF, 0xBB, 0xBF]);
    let end = total_bytes.min(limit.clamp(1, 131_072));
    let slice = &bytes[..end];

    let mut items = Vec::new();
    let mut truncated = end < total_bytes;
    let mut codepoint_count = 0usize;
    let mut invalid_count = 0usize;
    let mut cursor = 0usize;

    while cursor < slice.len() {
        match std::str::from_utf8(&slice[cursor..]) {
            Ok(valid) => {
                push_valid_scalars(
                    valid,
                    base_offset + cursor,
                    show,
                    &mut items,
                    &mut truncated,
                    &mut codepoint_count,
                );
                break;
            }
            Err(err) => {
                let valid_len = err.valid_up_to();
                if valid_len > 0 {
                    let valid = std::str::from_utf8(&slice[cursor..cursor + valid_len])
                        .expect("prefix up to valid_up_to is valid UTF-8");
                    push_valid_scalars(
                        valid,
                        base_offset + cursor,
                        show,
                        &mut items,
                        &mut truncated,
                        &mut codepoint_count,
                    );
                    cursor += valid_len;
                }

                let bad_len = err.error_len().unwrap_or(slice.len() - cursor);
                let bad_slice = &slice[cursor..cursor + bad_len];
                let abs_start = base_offset + cursor;
                let bad_span = ByteSpan::new(abs_start, abs_start + bad_len);
                invalid_count += 1;

                if items.len() < MAX_RETURNED_ITEMS {
                    let invalid_view = evaluate_view(bad_slice, abs_start, invalid)?;
                    items.push(UnicodeItem {
                        valid: false,
                        scalar: None,
                        kind: "invalid",
                        text: format_bytes_hex(bad_slice),
                        is_control: false,
                        span: bad_span,
                        invalid_view: Some(Box::new(invalid_view)),
                    });
                } else {
                    truncated = true;
                }
                cursor += bad_len;
            }
        }
    }

    Ok(UnicodeProjection::Active {
        encoding,
        total_bytes,
        is_valid_utf8: invalid_count == 0,
        has_bom,
        codepoint_count,
        invalid_count,
        show_kind: show.kind_name(),
        truncated,
        items,
    })
}

fn push_valid_scalars(
    valid: &str,
    base_offset: usize,
    show: &ScalarViewSpec,
    items: &mut Vec<UnicodeItem>,
    truncated: &mut bool,
    codepoint_count: &mut usize,
) {
    for (local_idx, ch) in valid.char_indices() {
        *codepoint_count += 1;
        if items.len() < MAX_RETURNED_ITEMS {
            let abs_start = base_offset + local_idx;
            let abs_end = abs_start + ch.len_utf8();
            let cp = ch as u32;
            let rendered = show.render_scalar(cp, 0x10_FFFF);
            items.push(UnicodeItem {
                valid: true,
                scalar: Some(cp),
                kind: rendered.kind,
                text: rendered.text,
                is_control: rendered.is_control,
                span: ByteSpan::new(abs_start, abs_end),
                invalid_view: None,
            });
        } else {
            *truncated = true;
        }
    }
}

fn format_bytes_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Format module descriptor for `unicode`.
pub struct UnicodeFormatModule;

const UNICODE_FUNCTIONS: [FunctionDescriptor; 2] = [
    FunctionDescriptor {
        id: "unicode",
        module_id: "unicode",
        name: "Unicode",
        input_type: ValueType::Bytes,
        output_type: ValueType::View,
        summary: "Decode bytes as Unicode scalars and render valid scalars and invalid byte sequences with composable functions.",
    },
    FunctionDescriptor {
        id: "font",
        module_id: "unicode",
        name: "Font",
        input_type: ValueType::U32,
        output_type: ValueType::View,
        summary: "Render a Unicode scalar value using the active UI font.",
    },
];

impl FormatModule for UnicodeFormatModule {
    fn descriptor(&self) -> FormatDescriptor {
        FormatDescriptor {
            id: "unicode",
            name: "Unicode Text",
            summary: "Decode UTF-8 (UTF-16/UTF-32 planned) and compose scalar or invalid-byte views.",
            category: "text",
        }
    }

    fn functions(&self) -> &'static [FunctionDescriptor] {
        &UNICODE_FUNCTIONS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numeral::RadixConfig;

    #[test]
    fn formats_unicode_scalars_with_radix_without_u_plus_prefix() {
        let bytes = "Aé€😀".as_bytes();
        let proj = eval_unicode(
            bytes,
            0,
            UnicodeEncoding::Utf8,
            &ScalarViewSpec::Radix(RadixConfig::hex(true)),
            &ByteViewSpec::default(),
            4096,
        )
        .unwrap();

        match proj {
            UnicodeProjection::Active { items, .. } => {
                let texts: Vec<&str> = items.iter().map(|i| i.text.as_str()).collect();
                assert_eq!(texts, vec!["41", "E9", "20AC", "1F600"]);
                assert_eq!(items[1].span, ByteSpan::new(1, 3));
                assert_eq!(items[3].span, ByteSpan::new(6, 10));
            }
            _ => panic!("Expected active UTF-8 projection"),
        }
    }

    #[test]
    fn delegates_invalid_utf8_bytes_to_nested_byte_view_spec() {
        let bytes = [b'O', 0xFF, b'!'];
        let proj = eval_unicode(
            &bytes,
            100,
            UnicodeEncoding::Utf8,
            &ScalarViewSpec::Font { show_controls: true },
            &ByteViewSpec::Bytes {
                item: ScalarViewSpec::Radix(RadixConfig::binary(false)),
                columns: None,
                limit: 64,
            },
            4096,
        )
        .unwrap();

        match proj {
            UnicodeProjection::Active {
                is_valid_utf8,
                invalid_count,
                items,
                ..
            } => {
                assert!(!is_valid_utf8);
                assert_eq!(invalid_count, 1);
                assert!(!items[1].valid);
                assert_eq!(items[1].span, ByteSpan::new(101, 102));
                let inv = items[1].invalid_view.as_ref().unwrap();
                match inv.as_ref() {
                    ViewNode::Bytes(bp) => {
                        assert_eq!(bp.items[0].text, "11111111");
                        assert_eq!(bp.items[0].span, ByteSpan::new(101, 102));
                    }
                    _ => panic!("Expected nested Bytes view"),
                }
            }
            _ => panic!("Expected active projection"),
        }
    }
}
