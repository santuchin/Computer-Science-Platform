//! Configurable CSV table inspector module (`csv`).
//!
//! Splits byte slices by configurable `&[u8]` column and row separators,
//! distinguishes existing empty cells (`Some(b"")`) from non-existent/missing
//! cells (`None`), and evaluates every existing cell through any `&[u8] -> View`
//! pipeline with exact artifact byte-span provenance.

use csp_core::{
    ByteSpan, FormatDescriptor, FormatError, FormatModule, FunctionDescriptor, JsonValue, ValueType,
};

use crate::pipeline::{evaluate_view, ByteViewSpec, ViewNode};

/// An existing CSV cell (`Some`) with its evaluated nested view and exact byte span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvCell {
    pub span: ByteSpan,
    pub view: ViewNode,
}

/// A parsed CSV row padded to `max_columns` (`None` = cell does not exist in this row).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvRow {
    pub row_index: usize,
    pub span: ByteSpan,
    pub cells: Vec<Option<CsvCell>>,
}

/// Complete CSV table projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvProjection {
    pub total_rows: usize,
    pub max_columns: usize,
    pub column_separator: String,
    pub row_separator: String,
    pub rows: Vec<CsvRow>,
}

impl CsvProjection {
    /// Serializes the CSV projection into JSON for the Web IDE.
    pub fn to_json(&self) -> JsonValue {
        let rows_json = self
            .rows
            .iter()
            .map(|row| {
                JsonValue::Object(vec![
                    ("row_index".into(), JsonValue::UInt(row.row_index as u64)),
                    ("byte_start".into(), JsonValue::UInt(row.span.start as u64)),
                    ("byte_end".into(), JsonValue::UInt(row.span.end as u64)),
                    (
                        "cells".into(),
                        JsonValue::Array(row.cells.iter().map(opt_cell_to_json).collect()),
                    ),
                ])
            })
            .collect();

        JsonValue::Object(vec![
            ("fn".into(), JsonValue::Str("csv".into())),
            ("total_rows".into(), JsonValue::UInt(self.total_rows as u64)),
            ("max_columns".into(), JsonValue::UInt(self.max_columns as u64)),
            (
                "column_separator".into(),
                JsonValue::Str(self.column_separator.clone()),
            ),
            (
                "row_separator".into(),
                JsonValue::Str(self.row_separator.clone()),
            ),
            (
                "literal_escaping_status".into(),
                JsonValue::Str("planned".into()),
            ),
            ("rows".into(), JsonValue::Array(rows_json)),
        ])
    }
}

fn opt_cell_to_json(cell: &Option<CsvCell>) -> JsonValue {
    match cell {
        Some(c) => JsonValue::Object(vec![
            ("missing".into(), JsonValue::Bool(false)),
            ("byte_start".into(), JsonValue::UInt(c.span.start as u64)),
            ("byte_end".into(), JsonValue::UInt(c.span.end as u64)),
            ("view".into(), c.view.to_json()),
        ]),
        None => JsonValue::Object(vec![("missing".into(), JsonValue::Bool(true))]),
    }
}

/// Evaluates `bytes` as a delimited CSV table, invoking `cells` (`&[u8] -> View`) on each existing cell.
#[allow(clippy::too_many_arguments)]
pub fn eval_csv(
    bytes: &[u8],
    base_offset: usize,
    column_sep: &[u8],
    row_sep: &[u8],
    cells_spec: &ByteViewSpec,
    limit_rows: usize,
) -> Result<CsvProjection, FormatError> {
    if column_sep.is_empty() {
        return Err(FormatError("Column separator cannot be empty.".into()));
    }
    if row_sep.is_empty() {
        return Err(FormatError("Row separator cannot be empty.".into()));
    }

    let col_sep_display = String::from_utf8_lossy(column_sep).into_owned();
    let row_sep_display = String::from_utf8_lossy(row_sep).into_owned();
    let clamped_limit = limit_rows.clamp(1, 2000);

    if bytes.is_empty() {
        return Ok(CsvProjection {
            total_rows: 0,
            max_columns: 0,
            column_separator: col_sep_display,
            row_separator: row_sep_display,
            rows: Vec::new(),
        });
    }

    let mut raw_rows: Vec<(usize, usize)> = Vec::new();
    let mut row_start = 0usize;
    let mut pos = 0usize;
    while pos + row_sep.len() <= bytes.len() {
        if &bytes[pos..pos + row_sep.len()] == row_sep {
            raw_rows.push((row_start, pos));
            pos += row_sep.len();
            row_start = pos;
        } else {
            pos += 1;
        }
    }
    raw_rows.push((row_start, bytes.len()));

    let total_rows = raw_rows.len();
    let mut max_columns = 0usize;
    let mut parsed_rows: Vec<CsvRow> = Vec::with_capacity(total_rows.min(clamped_limit + 1));

    for (idx, (r_start, r_end)) in raw_rows.into_iter().take(clamped_limit + 1).enumerate() {
        let row_slice = &bytes[r_start..r_end];
        let mut row_cells: Vec<Option<CsvCell>> = Vec::new();
        if !row_slice.is_empty() {
            let mut cell_start = 0usize;
            let mut c_pos = 0usize;

            while c_pos + column_sep.len() <= row_slice.len() {
                if &row_slice[c_pos..c_pos + column_sep.len()] == column_sep {
                    let slice_bytes = &row_slice[cell_start..c_pos];
                    let abs_start = base_offset + r_start + cell_start;
                    let abs_end = base_offset + r_start + c_pos;
                    let view = evaluate_view(slice_bytes, abs_start, cells_spec)?;
                    row_cells.push(Some(CsvCell {
                        span: ByteSpan::new(abs_start, abs_end),
                        view,
                    }));
                    c_pos += column_sep.len();
                    cell_start = c_pos;
                } else {
                    c_pos += 1;
                }
            }

            let slice_bytes = &row_slice[cell_start..];
            let abs_start = base_offset + r_start + cell_start;
            let abs_end = base_offset + r_end;
            let view = evaluate_view(slice_bytes, abs_start, cells_spec)?;
            row_cells.push(Some(CsvCell {
                span: ByteSpan::new(abs_start, abs_end),
                view,
            }));
        }

        max_columns = max_columns.max(row_cells.len());
        parsed_rows.push(CsvRow {
            row_index: idx,
            span: ByteSpan::new(base_offset + r_start, base_offset + r_end),
            cells: row_cells,
        });
    }

    for row in &mut parsed_rows {
        while row.cells.len() < max_columns {
            row.cells.push(None);
        }
    }

    let rows: Vec<CsvRow> = parsed_rows.into_iter().take(clamped_limit).collect();

    Ok(CsvProjection {
        total_rows,
        max_columns,
        column_separator: col_sep_display,
        row_separator: row_sep_display,
        rows,
    })
}

/// Format module descriptor for `csv`.
pub struct CsvFormatModule;

const CSV_FUNCTIONS: [FunctionDescriptor; 1] = [FunctionDescriptor {
    id: "csv",
    module_id: "csv",
    name: "CSV",
    input_type: ValueType::Bytes,
    output_type: ValueType::View,
    summary: "Split bytes by column and row separators and evaluate each existing cell through any &[u8] -> View function.",
}];

impl FormatModule for CsvFormatModule {
    fn descriptor(&self) -> FormatDescriptor {
        FormatDescriptor {
            id: "csv",
            name: "CSV Table",
            summary: "Delimited table projection with composable cell byte interpretation and missing-cell tracking.",
            category: "tabular",
        }
    }

    fn functions(&self) -> &'static [FunctionDescriptor] {
        &CSV_FUNCTIONS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numeral::RadixConfig;
    use crate::pipeline::ScalarViewSpec;

    #[test]
    fn distinguishes_empty_existing_cells_from_missing_cells() {
        let input = b"A,,C\nShort,Row\n";
        let proj = eval_csv(
            input,
            0,
            b",",
            b"\n",
            &ByteViewSpec::Bytes {
                item: ScalarViewSpec::Radix(RadixConfig::hex(false)),
                columns: None,
                limit: 256,
            },
            100,
        )
        .unwrap();

        assert_eq!(proj.max_columns, 3);
        assert_eq!(proj.total_rows, 3);
        assert_eq!(proj.rows.len(), 3);

        // Row 0 middle cell exists and is empty (span [2..2)).
        let empty_cell = proj.rows[0].cells[1].as_ref().expect("empty cell exists");
        assert!(empty_cell.span.is_empty());
        assert_eq!(empty_cell.span, ByteSpan::new(2, 2));

        // Row 1 third cell does not exist (`None`).
        assert!(proj.rows[1].cells[2].is_none());

        // Row 2 (after trailing `\n`) exists with zero data bytes and all cells `None`.
        assert_eq!(proj.rows[2].span, ByteSpan::new(15, 15));
        assert_eq!(proj.rows[2].cells.len(), 3);
        assert!(proj.rows[2].cells.iter().all(Option::is_none));

        // Without trailing `\n`, only 2 rows exist.
        let no_trail = eval_csv(
            b"A,,C\nShort,Row",
            0,
            b",",
            b"\n",
            &ByteViewSpec::Bytes {
                item: ScalarViewSpec::Radix(RadixConfig::hex(false)),
                columns: None,
                limit: 256,
            },
            100,
        )
        .unwrap();
        assert_eq!(no_trail.total_rows, 2);

        // Inner byte spans inside nested `bytes` view remain artifact-absolute.
        let short_cell = proj.rows[1].cells[0].as_ref().unwrap();
        match &short_cell.view {
            ViewNode::Bytes(bp) => {
                assert_eq!(bp.items[0].text, "53"); // 'S'
                assert_eq!(bp.items[0].span, ByteSpan::new(5, 6));
            }
            _ => panic!("Expected nested Bytes view"),
        }
    }

    #[test]
    fn supports_arbitrary_nesting_depth_without_artificial_cap() {
        let input = b"a,b\n";
        let mut spec = ByteViewSpec::Bytes {
            item: ScalarViewSpec::Radix(RadixConfig::hex(false)),
            columns: None,
            limit: 64,
        };
        for _ in 0..6 {
            spec = ByteViewSpec::Csv {
                column_separator: b";".to_vec(),
                row_separator: b"|".to_vec(),
                cells: Box::new(spec),
                limit_rows: 100,
            };
        }
        let proj = eval_csv(input, 0, b",", b"\n", &spec, 100).unwrap();
        assert_eq!(proj.rows[0].cells[0].as_ref().unwrap().span, ByteSpan::new(0, 1));
    }

    #[test]
    fn preserves_trailing_row_separator_and_blank_lines_losslessly() {
        let cell_spec = ByteViewSpec::Bytes {
            item: ScalarViewSpec::Radix(RadixConfig::hex(false)),
            columns: None,
            limit: 64,
        };

        let empty = eval_csv(b"", 0, b",", b"\n", &cell_spec, 100).unwrap();
        assert_eq!(empty.total_rows, 0);

        let only_nl = eval_csv(b"\n", 0, b",", b"\n", &cell_spec, 100).unwrap();
        assert_eq!(only_nl.total_rows, 2);
        assert!(only_nl.rows[0].cells.is_empty());
        assert!(only_nl.rows[1].cells.is_empty());

        let no_trail = eval_csv(b"a,b", 0, b",", b"\n", &cell_spec, 100).unwrap();
        assert_eq!(no_trail.total_rows, 1);
        assert!(no_trail.rows[0].cells.iter().all(Option::is_some));

        let with_trail = eval_csv(b"a,b\n", 0, b",", b"\n", &cell_spec, 100).unwrap();
        assert_eq!(with_trail.total_rows, 2);
        assert!(with_trail.rows[0].cells.iter().all(Option::is_some));
        assert!(with_trail.rows[1].cells.iter().all(Option::is_none));

        let with_empty_cells = eval_csv(b"a,b\n,", 0, b",", b"\n", &cell_spec, 100).unwrap();
        assert_eq!(with_empty_cells.total_rows, 2);
        assert!(with_empty_cells.rows[1].cells[0].as_ref().unwrap().span.is_empty());
        assert!(with_empty_cells.rows[1].cells[1].as_ref().unwrap().span.is_empty());
    }
}
