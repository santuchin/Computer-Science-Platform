//! Zero-dependency JSON parser and serializer.

use std::fmt::Write;

/// Minimal JSON value representation for zero-dependency API requests and responses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Int(i64),
    UInt(u64),
    Str(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    /// Returns the string slice if this value is [`JsonValue::Str`].
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    /// Returns the boolean if this value is [`JsonValue::Bool`].
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Returns a non-negative integer as `u64` if representable.
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Self::UInt(n) => Some(*n),
            Self::Int(n) if *n >= 0 => Some(*n as u64),
            _ => None,
        }
    }

    /// Returns a non-negative integer as `usize` if representable.
    pub fn as_usize(&self) -> Option<usize> {
        self.as_u64().and_then(|n| usize::try_from(n).ok())
    }

    /// Returns the slice of items if this value is [`JsonValue::Array`].
    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            Self::Array(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    /// Returns the entries slice if this value is [`JsonValue::Object`].
    pub fn as_object(&self) -> Option<&[(String, JsonValue)]> {
        match self {
            Self::Object(entries) => Some(entries.as_slice()),
            _ => None,
        }
    }

    /// Looks up a field on a [`JsonValue::Object`] by key (last entry wins if duplicated).
    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        let entries = self.as_object()?;
        entries.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Serializes this value into a valid UTF-8 JSON string.
    pub fn to_json_string(&self) -> String {
        let mut out = String::new();
        self.write_to(&mut out);
        out
    }

    fn write_to(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Self::Int(n) => {
                let _ = write!(out, "{n}");
            }
            Self::UInt(n) => {
                let _ = write!(out, "{n}");
            }
            Self::Str(s) => write_escaped_str(s, out),
            Self::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_to(out);
                }
                out.push(']');
            }
            Self::Object(entries) => {
                out.push('{');
                for (i, (k, v)) in entries.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_escaped_str(k, out);
                    out.push(':');
                    v.write_to(out);
                }
                out.push('}');
            }
        }
    }
}

/// Escapes a Rust string as a JSON string literal.
fn write_escaped_str(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Parses a UTF-8 JSON string into a [`JsonValue`].
pub fn parse_json(input: &str) -> Result<JsonValue, String> {
    let mut parser = JsonParser {
        bytes: input.as_bytes(),
        pos: 0,
    };
    parser.skip_ws();
    let val = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(format!(
            "Unexpected trailing characters in JSON at byte {}",
            parser.pos
        ));
    }
    Ok(val)
}

/// Extracts a top-level string field from a JSON object payload (e.g. `{"path": "..."}`).
pub fn extract_json_string_field(body: &str, target_key: &str) -> Option<String> {
    let val = parse_json(body).ok()?;
    val.get(target_key)?.as_str().map(str::to_owned)
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn expect(&mut self, expected: u8) -> Result<(), String> {
        match self.peek() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            Some(b) => Err(format!(
                "Expected '{}' at byte {}, found '{}'",
                expected as char, self.pos, b as char
            )),
            None => Err(format!(
                "Expected '{}' at byte {}, found EOF",
                expected as char, self.pos
            )),
        }
    }

    fn parse_value(&mut self) -> Result<JsonValue, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(JsonValue::Str),
            Some(b't') => self.parse_literal(b"true", JsonValue::Bool(true)),
            Some(b'f') => self.parse_literal(b"false", JsonValue::Bool(false)),
            Some(b'n') => self.parse_literal(b"null", JsonValue::Null),
            Some(b'-') | Some(b'0'..=b'9') => self.parse_integer(),
            Some(b) => Err(format!(
                "Unexpected character '{}' at byte {}",
                b as char, self.pos
            )),
            None => Err("Unexpected end of JSON input".into()),
        }
    }

    fn parse_literal(&mut self, lit: &[u8], val: JsonValue) -> Result<JsonValue, String> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err(format!("Invalid JSON literal at byte {}", self.pos))
        }
    }

    fn parse_integer(&mut self) -> Result<JsonValue, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let digits_start = self.pos;
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(format!("Leading zeros are not valid in JSON at byte {start}"));
                }
            }
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(format!("Invalid number at byte {start}")),
        }

        if matches!(self.peek(), Some(b'.' | b'e' | b'E')) {
            return Err(format!(
                "Floating-point numbers are not supported in integer JSON parser at byte {}",
                self.pos
            ));
        }

        let slice = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "Invalid UTF-8 in number".to_string())?;
        if self.bytes[start] == b'-' {
            if self.pos == digits_start {
                return Err(format!("Invalid negative number at byte {start}"));
            }
            let n = slice
                .parse::<i64>()
                .map_err(|_| format!("Integer out of i64 range: {slice}"))?;
            Ok(JsonValue::Int(n))
        } else {
            let n = slice
                .parse::<u64>()
                .map_err(|_| format!("Integer out of u64 range: {slice}"))?;
            Ok(JsonValue::UInt(n))
        }
    }

    fn parse_array(&mut self) -> Result<JsonValue, String> {
        self.expect(b'[')?;
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                    self.skip_ws();
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => return Err(format!("Expected ',' or ']' in array at byte {}", self.pos)),
            }
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, String> {
        self.expect(b'{')?;
        self.skip_ws();
        let mut entries = Vec::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect(b':')?;
            let val = self.parse_value()?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                    self.skip_ws();
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonValue::Object(entries));
                }
                _ => return Err(format!("Expected ',' or '}}' in object at byte {}", self.pos)),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self
                    .bytes
                    .get(self.pos)
                    .ok_or_else(|| "Unterminated escape sequence in JSON string".to_string())?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code) {
                            if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                return Err("Unpaired high UTF-16 surrogate in JSON string".into());
                            }
                            self.pos += 2;
                            let low = self.parse_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return Err("Invalid low UTF-16 surrogate in JSON string".into());
                            }
                            let combined = 0x10000
                                + ((u32::from(code) - 0xD800) << 10)
                                + (u32::from(low) - 0xDC00);
                            let ch = char::from_u32(combined)
                                .ok_or_else(|| "Invalid Unicode surrogate pair".to_string())?;
                            out.push(ch);
                        } else if (0xDC00..=0xDFFF).contains(&code) {
                            return Err("Unpaired low UTF-16 surrogate in JSON string".into());
                        } else {
                            let ch = char::from_u32(u32::from(code))
                                .ok_or_else(|| "Invalid Unicode scalar".to_string())?;
                            out.push(ch);
                        }
                    }
                    other => {
                        return Err(format!("Unsupported JSON escape '\\{}'", other as char));
                    }
                }
            } else if b < 0x20 {
                return Err("Unescaped control character in JSON string".into());
            } else {
                let rest = std::str::from_utf8(&self.bytes[self.pos..])
                    .map_err(|_| "Invalid UTF-8 in JSON string".to_string())?;
                let ch = rest
                    .chars()
                    .next()
                    .ok_or_else(|| "Unexpected EOF in JSON string".to_string())?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        Err("Unterminated JSON string".into())
    }

    fn parse_hex4(&mut self) -> Result<u16, String> {
        let hex_slice = self
            .bytes
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| "Incomplete \\uXXXX escape in JSON string".to_string())?;
        let hex_str = std::str::from_utf8(hex_slice)
            .map_err(|_| "Invalid UTF-8 in \\uXXXX escape".to_string())?;
        let code = u16::from_str_radix(hex_str, 16)
            .map_err(|_| format!("Invalid hex digits in \\u{hex_str}"))?;
        self.pos += 4;
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_control_chars_quotes_and_utf8() {
        let val = JsonValue::Object(vec![
            ("text".into(), JsonValue::Str("a\"b\\c\n\x01é".into())),
            ("count".into(), JsonValue::UInt(42)),
            ("ok".into(), JsonValue::Bool(true)),
        ]);
        assert_eq!(
            val.to_json_string(),
            r#"{"text":"a\"b\\c\n\u0001é","count":42,"ok":true}"#
        );
    }

    #[test]
    fn parses_nested_json_structures_and_surrogates() {
        let raw = r#"{
            "fn": "csv",
            "header": false,
            "limit": 500,
            "neg": -12,
            "null_field": null,
            "arr": [1, true, "😀", "\uD83D\uDE00"],
            "cells": { "fn": "bytes", "columns": null }
        }"#;
        let parsed = parse_json(raw).expect("valid JSON");
        assert_eq!(parsed.get("fn").and_then(JsonValue::as_str), Some("csv"));
        assert_eq!(parsed.get("header").and_then(JsonValue::as_bool), Some(false));
        assert_eq!(parsed.get("limit").and_then(JsonValue::as_usize), Some(500));
        assert_eq!(parsed.get("neg"), Some(&JsonValue::Int(-12)));
        assert_eq!(parsed.get("null_field"), Some(&JsonValue::Null));
        let arr = parsed.get("arr").and_then(JsonValue::as_array).unwrap();
        assert_eq!(arr[2].as_str(), Some("😀"));
        assert_eq!(arr[3].as_str(), Some("😀"));
        assert_eq!(
            parsed
                .get("cells")
                .and_then(|c| c.get("fn"))
                .and_then(JsonValue::as_str),
            Some("bytes")
        );
    }

    #[test]
    fn rejects_invalid_json_and_trailing_tokens() {
        assert!(parse_json(r#"{"a": 1} trailing"#).is_err());
        assert!(parse_json(r#"{"a": 01}"#).is_err());
        assert!(parse_json(r#"{"a": 1.5}"#).is_err());
        assert!(parse_json(r#"{"a": "unterminated"#).is_err());
    }

    #[test]
    fn extracts_windows_path_with_escaped_backslashes() {
        let body = r#"{"other": 123, "path": "C:\\Users\\Santuchin\\Desktop\\test.csv"}"#;
        assert_eq!(
            extract_json_string_field(body, "path").as_deref(),
            Some(r"C:\Users\Santuchin\Desktop\test.csv")
        );
    }
}
