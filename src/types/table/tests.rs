use super::*;
use serde_json::json;

#[test]
fn raw_card_width_only_reads_column_widths() {
    let data = json!({
        "columns": [{ "width": 120.0 }, { "width": "bad" }, {}],
        "rows": [{ "cells": [{ "value": "a" }, { "value": "b" }, { "value": "c" }] }]
    });
    assert_eq!(card_width_from_value(&data), 320.0);
    assert_eq!(card_width_from_value(&json!({})), DEFAULT_TABLE_W);
    // 列缺失但行更宽：与 `from_value` 一样补默认列宽。
    assert_eq!(
        card_width_from_value(&json!({
            "rows": [{ "cells": [{ "value": "a" }, { "value": "b" }, { "value": "c" }, { "value": "d" }] }]
        })),
        400.0
    );
}

#[test]
fn default_table_is_four_by_three_with_a_grey_header() {
    let t = default_table();
    assert_eq!(t.rows.len(), 4);
    assert_eq!(t.columns.len(), 3);
    assert!(t.rows.iter().all(|r| r.cells.len() == 3));
    assert!(t.rows[0].cells.iter().all(|c| c.color.as_deref() == Some(HEADER_COLOR)));
    assert!(
        t.rows[1..]
            .iter()
            .flat_map(|r| r.cells.iter())
            .all(|c| c.color.is_none())
    );
    assert!(t.rows.iter().flat_map(|r| r.cells.iter()).all(|c| c.value.is_empty()));
    assert_eq!(t.version, TABLE_DATA_VERSION);
}

#[test]
fn labels_are_generated_not_stored() {
    assert_eq!(column_label(0), "A");
    assert_eq!(column_label(2), "C");
    assert_eq!(column_label(25), "Z");
    assert_eq!(column_label(26), "AA");
    assert_eq!(row_label(0), "1");
    assert_eq!(row_label(3), "4");
    assert!(!default_table().extra.contains_key("labels"));
}

#[test]
fn unknown_keys_survive_at_every_level() {
    let src = json!({
        "version": 1,
        "futureTableField": {"x": 1},
        "columns": [{"width": 120, "futureColumn": "c"}],
        "rows": [{
            "futureRow": 2,
            "cells": [{
                "value": "x",
                "type": "number",
                "align": "right",
                "color": "gray",
                "formula": "=1+1",
                "futureCell": [1, 2]
            }]
        }]
    });
    let t = from_value(&src);
    let out = to_value(&t);
    assert_eq!(out["futureTableField"], json!({"x": 1}));
    assert_eq!(out["columns"][0]["futureColumn"], json!("c"));
    assert_eq!(out["columns"][0]["width"], json!(120.0));
    assert_eq!(out["rows"][0]["futureRow"], json!(2));
    assert_eq!(out["rows"][0]["cells"][0]["formula"], json!("=1+1"));
    assert_eq!(out["rows"][0]["cells"][0]["futureCell"], json!([1, 2]));
    assert_eq!(t.rows[0].cells[0].cell_type, CellType::Number);
    assert_eq!(t.rows[0].cells[0].align, Align::Right);
}

#[test]
fn defaults_are_omitted_on_write() {
    let t = default_table();
    let out = to_value(&t);
    let cell = &out["rows"][1]["cells"][0];
    assert_eq!(cell["value"], json!(""));
    assert!(cell.get("type").is_none());
    assert!(cell.get("align").is_none());
    assert!(cell.get("color").is_none());
}

#[test]
fn title_and_visibility_default_on_for_new_tables_and_round_trip() {
    let t = default_table();
    assert!(t.title.is_empty());
    assert!(t.show_title, "新建表默认显示标题带");
    assert!(to_value(&t).get("title").is_none());
    assert_eq!(to_value(&t)["showTitle"], json!(true));

    // 老表显式数据缺 showTitle → 也按 true（与 group 一致，升级后已有表也显示标题带）。
    let old = from_value(&json!({
        "version": 1,
        "columns": [{"width": 100}],
        "rows": [{"cells": [{"value": "a"}]}]
    }));
    assert!(old.show_title);

    let src = json!({
        "version": 1,
        "title": "Quarterly report",
        "showTitle": true,
        "futureTableField": {"x": 1},
        "columns": [{"width": 100}],
        "rows": [{"cells": [{"value": "a"}]}]
    });
    let t = from_value(&src);
    assert_eq!(t.title, "Quarterly report");
    assert!(t.show_title);
    let out = to_value(&t);
    assert_eq!(out["title"], json!("Quarterly report"));
    assert_eq!(out["showTitle"], json!(true));
    assert_eq!(out["futureTableField"], json!({"x": 1}));
    assert!(!t.extra.contains_key("title"));
    assert!(!t.extra.contains_key("showTitle"));
}

#[test]
fn title_is_clamped_and_validated() {
    let long = "x".repeat(MAX_TITLE_CHARS + 20);
    let t = from_value(&json!({"title": long}));
    assert_eq!(t.title.chars().count(), MAX_TITLE_CHARS);
    let mut too_long = default_table();
    too_long.title = "x".repeat(MAX_TITLE_CHARS + 1);
    assert!(validate(&too_long).is_err());
}

#[test]
fn empty_data_renders_the_default_table() {
    let t = from_value(&json!({}));
    assert_eq!(t.rows.len(), DEFAULT_ROWS);
    assert_eq!(t.columns.len(), DEFAULT_COLS);
}

#[test]
fn malformed_shapes_are_padded_and_truncated() {
    let t = from_value(&json!({
        "columns": [{"width": "bad"}, {"width": -1}],
        "rows": [
            {"cells": [{"value": "a"}]},
            {"cells": [{"value": "b"}, {"value": "c"}, {"value": "d"}]}
        ]
    }));
    assert_eq!(t.columns.len(), 3);
    assert_eq!(t.rows.len(), 2);
    assert!(t.rows.iter().all(|r| r.cells.len() == 3));
    assert_eq!(t.columns[0].width, DEFAULT_COL_W);
    assert_eq!(t.columns[1].width, DEFAULT_COL_W);
    assert_eq!(t.rows[1].cells[2].value, "d");
}

#[test]
fn values_keep_forced_newlines_and_are_capped() {
    let t = from_value(&json!({
        "rows": [{"cells": [{"value": "a\tb\nc"}, {"value": "x".repeat(MAX_CELL_CHARS + 10)}]}],
        "columns": [{"width": 100}, {"width": 100}]
    }));
    assert_eq!(t.rows[0].cells[0].value, "a b\nc");
    assert_eq!(t.rows[0].cells[1].value.chars().count(), MAX_CELL_CHARS);
}

#[test]
fn hidden_title_survives_a_round_trip() {
    let mut t = default_table();
    t.show_title = false;
    let out = to_value(&t);
    assert_eq!(out["showTitle"], json!(false));
    assert!(!from_value(&out).show_title);
}

#[test]
fn multiline_commit_and_tsv_rules() {
    assert_eq!(commit_text(CellType::Text, "a\nb"), "a\nb");
    assert_eq!(commit_text(CellType::Auto, "a\nb"), "a\nb");
    assert_eq!(commit_text(CellType::Number, "1\n2"), "1 2");
    let t = from_value(&json!({
        "columns": [{"width": 100}, {"width": 100}],
        "rows": [{"cells": [{"value": "a\nb"}, {"value": "c"}]}]
    }));
    assert_eq!(to_tsv(&t), "a b\tc");
}

#[test]
fn multiline_cells_make_taller_rows() {
    let t = from_value(&json!({
        "rows": [
            {"cells": [{"value": "a\nb\nc"}, {"value": "x"}]},
            {"cells": [{"value": "one"}, {"value": "two"}]}
        ],
        "columns": [{"width": 100}, {"width": 100}]
    }));
    assert_eq!(cell_lines(&t.rows[0].cells[0].value), 3);
    assert_eq!(row_height(&t.rows[0]), CELL_H + 2.0 * CELL_LINE_H);
    assert_eq!(row_height(&t.rows[1]), CELL_H);
    assert_eq!(
        t.rows.iter().map(row_height).sum::<f64>(),
        CELL_H * 2.0 + 2.0 * CELL_LINE_H
    );
}

#[test]
fn retired_table_viewport_fields_are_dropped() {
    let t = from_value(&json!({
        "columns": [{"width": 100}],
        "rows": [{"cells": [{"value": "x"}]}],
        "tableWidth": 80,
        "tableHeight": 40,
    }));
    assert!(t.extra.get("tableWidth").is_none());
    assert!(t.extra.get("tableHeight").is_none());
    let out = to_value(&t);
    assert!(out.get("tableWidth").is_none());
    assert!(out.get("tableHeight").is_none());
}

#[test]
fn row_and_column_ops_respect_the_limits() {
    let mut t = default_table();
    assert!(insert_row(&mut t, 1));
    assert_eq!(t.rows.len(), 5);
    assert!(delete_row(&mut t, 1));
    assert_eq!(t.rows.len(), 4);
    assert!(insert_column(&mut t, 1));
    assert_eq!(t.columns.len(), 4);
    assert!(t.rows.iter().all(|r| r.cells.len() == 4));
    assert_eq!(
        t.rows[0].cells[1].color.as_deref(),
        Some(HEADER_COLOR),
        "新列首格继承首行底色"
    );
    assert!(
        t.rows[1..].iter().all(|r| r.cells[1].color.is_none()),
        "新列其余格仍为白"
    );
    assert!(delete_column(&mut t, 1));
    assert_eq!(t.columns.len(), 3);
    assert!(t.rows.iter().all(|r| r.cells.len() == 3));

    while t.rows.len() < MAX_ROWS {
        let at = t.rows.len();
        assert!(insert_row(&mut t, at));
    }
    assert!(!insert_row(&mut t, 0));
    while t.columns.len() < MAX_COLS {
        let at = t.columns.len();
        assert!(insert_column(&mut t, at));
    }
    assert!(!insert_column(&mut t, 0));
}

#[test]
fn last_row_and_column_cannot_be_deleted() {
    let mut t = empty_table();
    assert!(!delete_row(&mut t, 0));
    assert!(!delete_column(&mut t, 0));
}

#[test]
fn move_row_and_column_keep_payload_together() {
    let mut t = default_table();
    t.rows[0].cells[0].value = "first".into();
    t.rows[2].cells[0].value = "third".into();
    assert!(move_row(&mut t, 2, 0));
    assert_eq!(t.rows[0].cells[0].value, "third");
    assert_eq!(t.rows[1].cells[0].value, "first");

    t.columns[0].width = 140.0;
    t.rows[0].cells[0].value = "colA".into();
    assert!(move_column(&mut t, 0, 2));
    assert_eq!(t.columns[2].width, 140.0);
    assert_eq!(t.rows[0].cells[2].value, "colA");
}

#[test]
fn tsv_round_trip_and_paste_expand_the_table() {
    let mut t = empty_table();
    let block = parse_tsv("a\tb\nc\td\n");
    assert_eq!(block, vec![vec!["a", "b"], vec!["c", "d"]]);
    assert!(paste_tsv(&mut t, 0, 0, &block));
    assert_eq!(t.rows.len(), 2);
    assert_eq!(t.columns.len(), 2);
    assert_eq!(to_tsv(&t), "a\tb\nc\td");
}

#[test]
fn csv_uses_stored_values_and_crlf() {
    let mut t = empty_table();
    let block = parse_tsv("Region\tShare\tWhen\nEast\t0.25\t2026-10-23");
    assert!(paste_tsv(&mut t, 0, 0, &block));
    assert_eq!(to_csv(&t), "Region,Share,When\r\nEast,0.25,2026-10-23");
}

#[test]
fn csv_quotes_fields_with_commas_quotes_and_newlines() {
    let mut t = empty_table();
    let block = vec![
        vec!["name".to_string(), "note".to_string()],
        vec!["a,b".to_string(), "\"quoted\"".to_string()],
        vec!["line".to_string(), "has newline".to_string()],
    ];
    assert!(paste_tsv(&mut t, 0, 0, &block));
    // 空尾格要保留列宽，不能吃掉逗号。
    assert_eq!(
        to_csv(&t),
        "name,note\r\n\"a,b\",\"\"\"quoted\"\"\"\r\nline,has newline"
    );

    let mut empty_tail = empty_table();
    let block = vec![
        vec!["a".to_string(), "b".to_string(), "c".to_string()],
        vec!["1".to_string(), String::new(), "3".to_string()],
    ];
    assert!(paste_tsv(&mut empty_tail, 0, 0, &block));
    assert_eq!(to_csv(&empty_tail), "a,b,c\r\n1,,3");

    // 单元格允许换行后，CSV 的引号转义必须继续覆盖 CR/LF。
    let mut raw = empty_table();
    raw.rows[0].cells[0].value = "x\ny".into();
    assert_eq!(to_csv(&raw), "\"x\ny\"");
}

#[test]
fn validate_rejects_over_cap_shapes_and_bytes() {
    let t = default_table();
    assert!(validate(&t).is_ok());

    let mut too_wide = t.clone();
    too_wide.columns = vec![Column::default(); MAX_COLS + 1];
    for row in &mut too_wide.rows {
        row.cells = vec![Cell::default(); MAX_COLS + 1];
    }
    assert!(validate(&too_wide).is_err());

    let mut too_long = t.clone();
    too_long.rows[1].cells[0].value = "x".repeat(MAX_CELL_CHARS + 1);
    assert!(validate(&too_long).is_err());
}

#[test]
fn version_support_is_explicit() {
    assert!(supports_version(1));
    assert!(!supports_version(2));
    assert_eq!(from_value(&json!({"version": 7})).version, 7);
}

#[test]
fn cell_types_only_accept_values_they_can_preserve() {
    assert!(CellType::Auto.accepts_value("11a"));
    assert!(CellType::Text.accepts_value("11a"));
    assert!(!CellType::Number.accepts_value("11a"));
    assert!(CellType::Number.accepts_value("11"));
    assert!(CellType::Number.accepts_value(""));
    assert!(!CellType::Number.accepts_value("NaN"));
    assert!(!CellType::Number.accepts_value("11,5"));
    assert!(CellType::Date.accepts_value("2026-10-21"));
    assert!(CellType::Date.accepts_value(""));
    assert!(!CellType::Date.accepts_value("11a"));
    assert!(!CellType::Date.accepts_value("2026-02-30"));
    assert!(CellType::Percent.accepts_value("0.25"));
    assert!(CellType::Percent.accepts_value("25%"));
    assert!(CellType::Percent.accepts_value(""));
    assert!(!CellType::Percent.accepts_value("x"));
}

#[test]
fn edit_type_detects_auto_iso_dates_for_the_calendar() {
    let auto_date = Cell {
        value: "2026-10-21".into(),
        ..Cell::default()
    };
    assert_eq!(edit_type(&auto_date), CellType::Date);
    let text_date = Cell {
        value: "2026-10-21".into(),
        cell_type: CellType::Text,
        ..Cell::default()
    };
    assert_eq!(edit_type(&text_date), CellType::Text);
    let percent = Cell {
        value: "0.25".into(),
        cell_type: CellType::Percent,
        ..Cell::default()
    };
    assert_eq!(edit_type(&percent), CellType::Percent);
}

#[test]
fn percent_stores_ratio_and_displays_percent() {
    let mut cell = Cell {
        value: "0.25".into(),
        cell_type: CellType::Percent,
        ..Cell::default()
    };
    assert_eq!(display_value(&cell), "25%");
    assert_eq!(edit_text(&cell), "25");
    assert_eq!(commit_text(CellType::Percent, "25"), "0.25");
    assert_eq!(commit_text(CellType::Percent, "25%"), "0.25");
    assert_eq!(commit_text(CellType::Percent, "12.5"), "0.125");
    assert_eq!(format_percent_ratio(1.5), "150%");

    cell.value = "0.333".into();
    assert_eq!(display_value(&cell), "33.3%");
}

#[test]
fn switching_percent_scales_without_changing_the_visible_amount() {
    let mut cell = Cell {
        value: "25".into(),
        cell_type: CellType::Number,
        ..Cell::default()
    };
    assert!(set_cell_type(&mut cell, CellType::Percent));
    assert_eq!(cell.cell_type, CellType::Percent);
    assert_eq!(cell.value, "0.25");
    assert_eq!(display_value(&cell), "25%");

    assert!(set_cell_type(&mut cell, CellType::Number));
    assert_eq!(cell.value, "25");
    assert_eq!(cell.cell_type, CellType::Number);

    let mut from_text = Cell {
        value: "12.5%".into(),
        cell_type: CellType::Text,
        ..Cell::default()
    };
    assert!(set_cell_type(&mut from_text, CellType::Percent));
    assert_eq!(from_text.value, "0.125");
}

#[test]
fn chart_config_round_trips_and_unknown_keys_survive() {
    let mut t = default_table();
    let mut chart = chart::ChartView::from_value(&json!({
        "visible": true,
        "type": "pie",
        "decimals": "1",
        "options": {"pie": {"valueCol": 1}},
        "futureTop": "keep"
    }))
    .expect("chart");
    chart.set_pie_value_col(Some(1));
    t.chart = Some(chart);
    let out = to_value(&t);
    assert_eq!(out["chart"]["visible"], json!(true));
    assert_eq!(out["chart"]["type"], json!("pie"));
    assert_eq!(out["chart"]["decimals"], json!("1"));
    assert_eq!(out["chart"]["options"]["pie"]["valueCol"], json!(1));
    assert_eq!(out["chart"]["futureTop"], json!("keep"));

    let back = from_value(&out);
    assert_eq!(back.chart, t.chart);
    assert!(!back.extra.contains_key("chart"));
}

#[test]
fn no_chart_key_means_no_chart_and_is_not_written() {
    let t = from_value(&json!({"version": 1}));
    assert!(t.chart.is_none());
    assert!(to_value(&t).get("chart").is_none());
}

#[test]
fn fit_col_width_rounds_up_to_ten_and_clamps() {
    // 文字 31 + 9px chrome = 40（正好下限）
    assert_eq!(fit_col_width(31.0), 40.0);
    assert_eq!(fit_col_width(32.0), 50.0);
    // 90 + 9 = 99 → 100；91 + 9 = 100 仍是一档；再多一点就进 110
    assert_eq!(fit_col_width(90.0), 100.0);
    assert_eq!(fit_col_width(91.0), 100.0);
    assert_eq!(fit_col_width(91.01), 110.0);
    // 上限 1000：991 + 9 = 1000；再宽也停在 1000
    assert_eq!(fit_col_width(991.0), 1000.0);
    assert_eq!(fit_col_width(5000.0), 1000.0);
}
