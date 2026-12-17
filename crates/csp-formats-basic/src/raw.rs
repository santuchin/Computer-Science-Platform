//! Raw bytes inspector module (`bytes`) — formats each byte via a `u8 -> View` scalar function.

use csp_core::{
    ByteSpan, FormatDescriptor, FormatModule, FunctionDescriptor, JsonValue, ValueType,
};

use crate::pipeline::ScalarViewSpec;

/// A single rendered byte item in a `bytes` projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteItem {
    pub index: usize,
    pub value: u8,
    pub kind: &'static str,
    pub text: String,
    pub is_control: bool,
    pub span: ByteSpan,
}

/// Complete `bytes` projection over a byte slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytesProjection {
    pub total_bytes: usize,
    pub base_offset: usize,
    pub limit: usize,
    pub truncated: bool,
    pub columns: Option<usize>,
    pub item_kind: &'static str,
    pub items: Vec<ByteItem>,
}

impl BytesProjection {
    /// Converts this projection into a JSON value for the Web IDE.
    pub fn to_json(&self) -> JsonValue {
        let items_json = self
            .items
            .iter()
            .map(|item| {
                JsonValue::Object(vec![
                    ("index".into(), JsonValue::UInt(item.index as u64)),
                    ("value".into(), JsonValue::UInt(u64::from(item.value))),
                    ("kind".into(), JsonValue::Str(item.kind.into())),
                    ("text".into(), JsonValue::Str(item.text.clone())),
                    ("control".into(), JsonValue::Bool(item.is_control)),
                    ("byte_start".into(), JsonValue::UInt(item.span.start as u64)),
                    ("byte_end".into(), JsonValue::UInt(item.span.end as u64)),
                ])
            })
            .collect();

        JsonValue::Object(vec![
            ("fn".into(), JsonValue::Str("bytes".into())),
            ("total_bytes".into(), JsonValue::UInt(self.total_bytes as u64)),
            ("base_offset".into(), JsonValue::UInt(self.base_offset as u64)),
            ("limit".into(), JsonValue::UInt(self.limit as u64)),
            ("truncated".into(), JsonValue::Bool(self.truncated)),
            (
                "columns".into(),
                match self.columns {
                    Some(c) => JsonValue::UInt(c as u64),
                    None => JsonValue::Null,
                },
            ),
            ("item_kind".into(), JsonValue::Str(self.item_kind.into())),
            ("items".into(), JsonValue::Array(items_json)),
        ])
    }
}

/// Evaluates `bytes` as pure raw bytes using `item` (`u8 -> View`) and optional `columns`.
pub fn eval_bytes(
    bytes: &[u8],
    base_offset: usize,
    item: &ScalarViewSpec,
    columns: Option<usize>,
    limit: usize,
) -> BytesProjection {
    let total_bytes = bytes.len();
    let clamped_limit = limit.clamp(1, 65_536);
    let clamped_columns = columns.map(|c| c.clamp(1, 64));
    let end = total_bytes.min(clamped_limit);
    let truncated = end < total_bytes;

    let items = bytes[..end]
        .iter()
        .enumerate()
        .map(|(i, &b)| {
            let abs = base_offset + i;
            let rendered = item.render_scalar(u32::from(b), u64::from(u8::MAX));
            ByteItem {
                index: abs,
                value: b,
                kind: rendered.kind,
                text: rendered.text,
                is_control: rendered.is_control,
                span: ByteSpan::new(abs, abs + 1),
            }
        })
        .collect();

    BytesProjection {
        total_bytes,
        base_offset,
        limit: clamped_limit,
        truncated,
        columns: clamped_columns,
        item_kind: item.kind_name(),
        items,
    }
}

/// Format module descriptor for `bytes`.
pub struct BytesFormatModule;

const BYTES_FUNCTIONS: [FunctionDescriptor; 1] = [FunctionDescriptor {
    id: "bytes",
    module_id: "bytes",
    name: "Bytes",
    input_type: ValueType::Bytes,
    output_type: ValueType::View,
    summary: "Render each raw byte using any scalar formatter (such as numeral::radix) with optional column wrapping.",
}];

impl FormatModule for BytesFormatModule {
    fn descriptor(&self) -> FormatDescriptor {
        FormatDescriptor {
            id: "bytes",
            name: "Raw Bytes",
            summary: "Inspect raw bytes using composable scalar formatters and optional column layout.",
            category: "binary",
        }
    }

    fn functions(&self) -> &'static [FunctionDescriptor] {
        &BYTES_FUNCTIONS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numeral::RadixConfig;

    #[test]
    fn evaluates_bytes_with_radix_and_optional_columns() {
        let data = [0x00, 0x0A, 0x41, 0xFF];
        let bin = eval_bytes(
            &data,
            5,
            &ScalarViewSpec::Radix(RadixConfig::binary(false)),
            None,
            1024,
        );
        assert_eq!(bin.columns, None);
        assert_eq!(bin.items[0].text, "00000000");
        assert_eq!(bin.items[0].span, ByteSpan::new(5, 6));
        assert_eq!(bin.items[2].text, "01000001");
        assert_eq!(bin.items[3].text, "11111111");

        let dec_trunc = eval_bytes(
            &data,
            0,
            &ScalarViewSpec::Radix(RadixConfig::decimal(true)),
            Some(2),
            1024,
        );
        assert_eq!(dec_trunc.columns, Some(2));
        let texts: Vec<&str> = dec_trunc.items.iter().map(|i| i.text.as_str()).collect();
        assert_eq!(texts, vec!["0", "10", "65", "255"]);
    }
}
