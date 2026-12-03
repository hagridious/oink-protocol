//! CSV 导入（`features/30`）：RFC 4180 的宽容解析，产出与手建表同形的 `Table`。
//! 首行当表头；其余单元格保持 `auto`；上限与手建表共用（`MAX_ROWS/COLS/DATA_BYTES`）。

use serde_json::Map;

use super::{
    Cell, Column, HEADER_COLOR, MAX_COLS, MAX_DATA_BYTES, MAX_ROWS, Row, TABLE_DATA_VERSION, Table,
    sanitize_cell_value, to_value,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvError {
    UnterminatedQuote,
    TooManyRows,
    TooManyCols,
    TooLarge,
}

/// 空 CSV → 1×1 空表；首行灰底；列数取最宽行，短行补空。
pub fn from_csv(raw: &str) -> Result<Table, CsvError> {
    let records = records(raw.strip_prefix('\u{feff}').unwrap_or(raw))?;
    if records.is_empty() {
        return Ok(super::empty_table());
    }
    if records.len() > MAX_ROWS {
        return Err(CsvError::TooManyRows);
    }
    let cols = records.iter().map(Vec::len).max().unwrap_or(1);
    if cols > MAX_COLS {
        return Err(CsvError::TooManyCols);
    }
    let table = Table {
        version: TABLE_DATA_VERSION,
        columns: vec![Column::default(); cols.max(1)],
        rows: records
            .iter()
            .enumerate()
            .map(|(r, record)| Row {
                cells: (0..cols)
                    .map(|c| Cell {
                        value: sanitize_cell_value(record.get(c).map(String::as_str).unwrap_or("")),
                        color: (r == 0).then(|| HEADER_COLOR.to_string()),
                        ..Cell::default()
                    })
                    .collect(),
                extra: Map::new(),
            })
            .collect(),
        title: String::new(),
        show_title: true,
        chart: None,
        extra: Map::new(),
    };
    let bytes = serde_json::to_string(&to_value(&table))
        .map_err(|_| CsvError::TooLarge)?
        .len();
    if bytes > MAX_DATA_BYTES {
        return Err(CsvError::TooLarge);
    }
    Ok(table)
}

/// 引号内允许逗号 / CR / LF / `""`；行尾 CRLF/LF/CR 都认；末尾换行不额外造空行。
fn records(raw: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut field_started = false;
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if quoted {
            if ch != '"' {
                field.push(ch);
            } else if chars.peek() == Some(&'"') {
                chars.next();
                field.push('"');
            } else {
                quoted = false;
            }
            continue;
        }
        match ch {
            '"' if !field_started => {
                quoted = true;
                field_started = true;
            }
            ',' => {
                row.push(std::mem::take(&mut field));
                field_started = false;
            }
            '\r' | '\n' => {
                if ch == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
                field_started = false;
            }
            _ => {
                field.push(ch);
                field_started = true;
            }
        }
    }
    if quoted {
        return Err(CsvError::UnterminatedQuote);
    }
    if field_started || !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::table::to_csv;

    #[test]
    fn header_quotes_bom_and_ragged_rows() {
        let t = from_csv("\u{feff}a,b\n1\n\"x,y\",\"he said \"\"hi\"\"\"\n").unwrap();
        assert_eq!(t.rows[0].cells[0].color.as_deref(), Some(HEADER_COLOR));
        assert_eq!(t.rows[1].cells[1].value, "");
        assert_eq!(t.rows[2].cells[0].value, "x,y");
        assert_eq!(t.rows[2].cells[1].value, "he said \"hi\"");
        assert_eq!(to_csv(&t), "a,b\r\n1,\r\n\"x,y\",\"he said \"\"hi\"\"\"");
    }

    #[test]
    fn empty_and_unclosed_inputs() {
        assert_eq!(
            (from_csv("").unwrap().columns.len(), from_csv("").unwrap().rows.len()),
            (1, 1)
        );
        assert_eq!(from_csv("a,\"b"), Err(CsvError::UnterminatedQuote));
    }

    #[test]
    fn quoted_newlines_stay_in_one_cell() {
        let t = from_csv("a,b\n\"line1\nline2\",2").unwrap();
        assert_eq!(t.rows[1].cells[0].value, "line1\nline2");
        assert_eq!(to_csv(&t), "a,b\r\n\"line1\nline2\",2");
    }

    #[test]
    fn row_and_column_limits() {
        assert_eq!(
            from_csv(&vec!["x"; MAX_ROWS + 1].join("\n")),
            Err(CsvError::TooManyRows)
        );
        assert_eq!(from_csv(&vec!["x"; MAX_COLS + 1].join(",")), Err(CsvError::TooManyCols));
    }
}
