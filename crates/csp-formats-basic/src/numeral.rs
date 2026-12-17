//! Positional numeral formatting module (`numeral`).
//!
//! Exports `radix(symbols, truncate) : u64 -> View`, supporting any positional
//! base `>= 2` with unique symbols and optional leading-zero truncation.

use csp_core::{FormatDescriptor, FormatError, FormatModule, FunctionDescriptor, ValueType};

/// Configuration for positional base formatting via [`RadixConfig::format_value`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadixConfig {
    pub symbols: Vec<char>,
    pub truncate: bool,
}

impl RadixConfig {
    /// Validates and constructs a [`RadixConfig`] from an ordered symbol alphabet.
    ///
    /// Domain constraints:
    /// - `symbols.len() >= 2`
    /// - All symbols must be unique
    pub fn new(symbols: impl IntoIterator<Item = char>, truncate: bool) -> Result<Self, FormatError> {
        let syms: Vec<char> = symbols.into_iter().collect();
        if syms.len() < 2 {
            return Err(FormatError(
                "Radix alphabet must contain at least 2 symbols.".into(),
            ));
        }
        for i in 0..syms.len() {
            for j in (i + 1)..syms.len() {
                if syms[i] == syms[j] {
                    return Err(FormatError(format!(
                        "Radix alphabet symbols must be unique (duplicate '{}').",
                        syms[i]
                    )));
                }
            }
        }
        Ok(Self {
            symbols: syms,
            truncate,
        })
    }

    /// Standard uppercase hexadecimal alphabet (`0`..`F`).
    pub fn hex(truncate: bool) -> Self {
        Self {
            symbols: "0123456789ABCDEF".chars().collect(),
            truncate,
        }
    }

    /// Standard decimal alphabet (`0`..`9`).
    pub fn decimal(truncate: bool) -> Self {
        Self {
            symbols: "0123456789".chars().collect(),
            truncate,
        }
    }

    /// Standard binary alphabet (`0`, `1`).
    pub fn binary(truncate: bool) -> Self {
        Self {
            symbols: vec!['0', '1'],
            truncate,
        }
    }

    /// Returns the positional radix (base) equal to `symbols.len()`.
    pub fn base(&self) -> usize {
        self.symbols.len()
    }

    /// Returns the alphabet as a single string.
    pub fn symbols_string(&self) -> String {
        self.symbols.iter().collect()
    }

    /// Computes the exact fixed digit width needed to represent `0..=max_value` in `base`.
    pub fn fixed_width(max_value: u64, base: u64) -> usize {
        debug_assert!(base >= 2);
        let mut width = 1usize;
        let mut v = max_value / base;
        while v > 0 {
            width += 1;
            v /= base;
        }
        width
    }

    /// Formats `value` in this positional radix without any prefix (`U+` or `0x`).
    ///
    /// When `truncate == false`, left-pads with `symbols[0]` to `fixed_width(max_value, base)`.
    pub fn format_value(&self, value: u64, max_value: u64) -> String {
        let base = self.symbols.len() as u64;
        let mut digits = Vec::new();
        let mut n = value;
        loop {
            let rem = (n % base) as usize;
            digits.push(self.symbols[rem]);
            n /= base;
            if n == 0 {
                break;
            }
        }
        if !self.truncate {
            let width = Self::fixed_width(max_value, base);
            while digits.len() < width {
                digits.push(self.symbols[0]);
            }
        }
        digits.into_iter().rev().collect()
    }
}

/// Format module descriptor for `numeral`.
pub struct NumeralFormatModule;

const NUMERAL_FUNCTIONS: [FunctionDescriptor; 1] = [FunctionDescriptor {
    id: "radix",
    module_id: "numeral",
    name: "Radix",
    input_type: ValueType::U64,
    output_type: ValueType::View,
    summary: "Format an integer in any positional base >= 2 with custom symbols and optional leading-zero truncation.",
}];

impl FormatModule for NumeralFormatModule {
    fn descriptor(&self) -> FormatDescriptor {
        FormatDescriptor {
            id: "numeral",
            name: "Numeral",
            summary: "Positional numeral systems with configurable symbol alphabets and truncation.",
            category: "scalar",
        }
    }

    fn functions(&self) -> &'static [FunctionDescriptor] {
        &NUMERAL_FUNCTIONS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_binary_decimal_and_hex_for_u8_and_unicode_scalar() {
        let bin_pad = RadixConfig::binary(false);
        assert_eq!(bin_pad.format_value(0, u64::from(u8::MAX)), "00000000");
        assert_eq!(bin_pad.format_value(0x41, u64::from(u8::MAX)), "01000001");

        let bin_trunc = RadixConfig::binary(true);
        assert_eq!(bin_trunc.format_value(0, u64::from(u8::MAX)), "0");
        assert_eq!(bin_trunc.format_value(5, u64::from(u8::MAX)), "101");

        let dec_pad = RadixConfig::decimal(false);
        assert_eq!(dec_pad.format_value(9, u64::from(u8::MAX)), "009");
        let dec_trunc = RadixConfig::decimal(true);
        assert_eq!(dec_trunc.format_value(9, u64::from(u8::MAX)), "9");

        let hex_u8 = RadixConfig::hex(false);
        assert_eq!(hex_u8.format_value(10, u64::from(u8::MAX)), "0A");
        let hex_u32_pad = RadixConfig::hex(false);
        assert_eq!(hex_u32_pad.format_value(0xE9, 0x10_FFFF), "0000E9");
        let hex_u32_trunc = RadixConfig::hex(true);
        assert_eq!(hex_u32_trunc.format_value(0x1F600, 0x10_FFFF), "1F600");
    }

    #[test]
    fn supports_custom_symbols_and_validates_domain() {
        let custom = RadixConfig::new(['.', '#'], false).unwrap();
        assert_eq!(custom.format_value(5, 7), "#.#");

        assert!(RadixConfig::new(['0'], false).is_err());
        assert!(RadixConfig::new(['0', '1', '0'], false).is_err());
    }
}
