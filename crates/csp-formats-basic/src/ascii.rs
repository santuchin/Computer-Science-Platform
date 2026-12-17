//! ASCII inspector module (`ascii`) — separates 7-bit ASCII (`0..=127`) from invalid bytes (`128..=255`).

use csp_core::{
    ByteSpan, FormatDescriptor, FormatModule, FunctionDescriptor, JsonValue, ValueType,
};

use crate::pipeline::ScalarViewSpec;

/// Single evaluated byte in an ASCII projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsciiItem {
    pub span: ByteSpan,
    pub value: u8,
    pub valid: bool,
    pub kind: &'static str,
    pub text: String,
    pub is_control: bool,
}

/// Complete ASCII projection over a byte slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsciiProjection {
    pub total_bytes: usize,
    pub valid_count: usize,
    pub invalid_count: usize,
    pub truncated: bool,
    pub show_kind: &'static str,
    pub invalid_kind: &'static str,
    pub items: Vec<AsciiItem>,
}

impl AsciiProjection {
    /// Serializes this projection into JSON for the Web IDE.
    pub fn to_json(&self) -> JsonValue {
        let items_json = self
            .items
            .iter()
            .map(|item| {
                JsonValue::Object(vec![
                    ("byte_start".into(), JsonValue::UInt(item.span.start as u64)),
                    ("byte_end".into(), JsonValue::UInt(item.span.end as u64)),
                    ("value".into(), JsonValue::UInt(u64::from(item.value))),
                    ("valid".into(), JsonValue::Bool(item.valid)),
                    ("kind".into(), JsonValue::Str(item.kind.into())),
                    ("text".into(), JsonValue::Str(item.text.clone())),
                    ("control".into(), JsonValue::Bool(item.is_control)),
                ])
            })
            .collect();

        JsonValue::Object(vec![
            ("fn".into(), JsonValue::Str("ascii".into())),
            ("total_bytes".into(), JsonValue::UInt(self.total_bytes as u64)),
            ("valid_count".into(), JsonValue::UInt(self.valid_count as u64)),
            ("invalid_count".into(), JsonValue::UInt(self.invalid_count as u64)),
            ("truncated".into(), JsonValue::Bool(self.truncated)),
            ("show_kind".into(), JsonValue::Str(self.show_kind.into())),
            ("invalid_kind".into(), JsonValue::Str(self.invalid_kind.into())),
            ("items".into(), JsonValue::Array(items_json)),
        ])
    }
}

/// Evaluates `bytes` as 7-bit ASCII (`0..=127`) with a separate scalar formatter for invalid bytes (`128..=255`).
pub fn eval_ascii(
    bytes: &[u8],
    base_offset: usize,
    show: &ScalarViewSpec,
    invalid: &ScalarViewSpec,
    limit: usize,
) -> AsciiProjection {
    let total_bytes = bytes.len();
    let clamped_limit = limit.clamp(1, 65_536);
    let end = total_bytes.min(clamped_limit);
    let truncated = end < total_bytes;

    let mut valid_count = 0usize;
    let mut invalid_count = 0usize;
    let mut items = Vec::with_capacity(end);

    for (i, &b) in bytes[..end].iter().enumerate() {
        let abs = base_offset + i;
        let valid = b <= 127;
        let rendered = if valid {
            valid_count += 1;
            show.render_scalar(u32::from(b), u64::from(u8::MAX))
        } else {
            invalid_count += 1;
            invalid.render_scalar(u32::from(b), u64::from(u8::MAX))
        };
        items.push(AsciiItem {
            span: ByteSpan::new(abs, abs + 1),
            value: b,
            valid,
            kind: rendered.kind,
            text: rendered.text,
            is_control: rendered.is_control,
        });
    }

    AsciiProjection {
        total_bytes,
        valid_count,
        invalid_count,
        truncated,
        show_kind: show.kind_name(),
        invalid_kind: invalid.kind_name(),
        items,
    }
}

/// Format module descriptor for `ascii`.
pub struct AsciiFormatModule;

const ASCII_FUNCTIONS: [FunctionDescriptor; 1] = [FunctionDescriptor {
    id: "ascii",
    module_id: "ascii",
    name: "ASCII",
    input_type: ValueType::Bytes,
    output_type: ValueType::View,
    summary: "Interpret 7-bit ASCII bytes (0-127) and route non-ASCII bytes (128-255) through an invalid handler.",
}];

impl FormatModule for AsciiFormatModule {
    fn descriptor(&self) -> FormatDescriptor {
        FormatDescriptor {
            id: "ascii",
            name: "ASCII Text",
            summary: "7-bit ASCII byte interpretation with explicit handling for out-of-range bytes.",
            category: "text",
        }
    }

    fn functions(&self) -> &'static [FunctionDescriptor] {
        &ASCII_FUNCTIONS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numeral::RadixConfig;

    #[test]
    fn splits_valid_ascii_from_invalid_high_bytes() {
        let input = [b'A', 0xC3, 0xA9, b'!'];
        let proj = eval_ascii(
            &input,
            10,
            &ScalarViewSpec::Font { show_controls: true },
            &ScalarViewSpec::Radix(RadixConfig::hex(false)),
            1024,
        );
        assert_eq!(proj.valid_count, 2);
        assert_eq!(proj.invalid_count, 2);
        assert_eq!(proj.items[0].text, "A");
        assert!(proj.items[0].valid);
        assert_eq!(proj.items[0].span, ByteSpan::new(10, 11));
        assert_eq!(proj.items[1].text, "C3");
        assert!(!proj.items[1].valid);
        assert_eq!(proj.items[1].span, ByteSpan::new(11, 12));
        assert_eq!(proj.items[2].text, "A9");
        assert!(!proj.items[2].valid);
    }
}
