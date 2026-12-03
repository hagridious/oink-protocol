//! **自动整理（Tidy up）的纯几何**：页头、排序、宽度目标、跨列瀑布流、snap
//! （规格 `docs/features/36-auto-layout.md`）。
//!
//! 本模块**不依赖 store / wasm**、带原生单测；前端 `Store::tidy_canvas` 与服务端 MCP
//! `tidy_board` 共用同一份放置算法，只在选项上分叉（`TidyOptions`）。

use std::collections::HashMap;

use crate::types::{Board, Card, CardKind, card_default_w, card_min_w, table};

/// 默认列宽（前端；服务端会按卡片宽度选 320/340/360）。
pub const COLUMN_W: f64 = 320.0;
/// 列间距 / 页头间距。
pub const GAP: f64 = 20.0;
/// 页面左/上边距。
pub const MARGIN: f64 = 20.0;
/// 横向 pan 上限（屏幕 px；前端调用方按 zoom 换算成世界 px 传进来）。
pub const H_MAX: f64 = 200.0;
/// 列数上限（规格：2-4）。
pub const MAX_COLS: usize = 4;
/// 高度兜底；与 `store::UNMEASURED_CARD_H` 同值，但 `types` 不能依赖 store。
pub const UNMEASURED_H: f64 = 320.0;
/// 页头 board 图标的尺寸。
const BOARD_W: f64 = 64.0;
const BOARD_H: f64 = 96.0;
const SHELF_ROW_PITCH: f64 = 120.0;
const GRID: f64 = 10.0;

/// 一次整理的参数。
#[derive(Clone, Copy, Debug)]
pub struct TidyOptions {
    /// 列宽 C。
    pub column_w: f64,
    pub margin: f64,
    pub gap: f64,
    /// 当前 zoom 下的世界可视宽。
    pub viewport_w: f64,
    /// `H_MAX` 换算到世界坐标后的上限。
    pub h_max: f64,
    pub max_cols: usize,
    /// 前端 true（改宽 + 两趟量高）；服务端 false（只挪位置）。
    pub resize: bool,
}

impl TidyOptions {
    /// 前端：当前 zoom 下的世界可视宽 + `H_MAX / zoom`。
    pub fn app(viewport_w: f64, h_max_world: f64) -> Self {
        Self {
            column_w: COLUMN_W,
            margin: MARGIN,
            gap: GAP,
            viewport_w,
            h_max: h_max_world,
            max_cols: MAX_COLS,
            resize: true,
        }
    }

    /// 服务端：固定 1280 页面 + 选定的列宽；不改宽。
    pub fn server(column_w: f64) -> Self {
        Self {
            column_w,
            margin: MARGIN,
            gap: GAP,
            viewport_w: 1280.0,
            h_max: H_MAX,
            max_cols: MAX_COLS,
            resize: false,
        }
    }
}

impl Default for TidyOptions {
    fn default() -> Self {
        Self::app(1280.0, H_MAX)
    }
}

/// 一张卡的去向；`w/columns` 是可选改动。
#[derive(Clone, Debug, PartialEq)]
pub struct CardPlan {
    pub id: String,
    pub x: f64,
    pub y: f64,
    /// 非 table：新 `cards.w`；table 为 `None`。
    pub w: Option<f64>,
    /// table：每列新 width。
    pub columns: Option<Vec<f64>>,
    /// 放置时用的高度（前端第二趟实测；服务端取 `cards.h`）。
    pub h: Option<f64>,
}

/// 一个 board 图标的去向。
#[derive(Clone, Debug, PartialEq)]
pub struct BoardPlan {
    pub id: String,
    pub x: f64,
    pub y: f64,
}

/// 一次整理的完整计划。
#[derive(Clone, Debug, Default)]
pub struct TidyPlan {
    pub cards: Vec<CardPlan>,
    pub boards: Vec<BoardPlan>,
    pub columns: usize,
    pub width: f64,
}

#[derive(Clone, Debug)]
struct WidthTarget {
    width: f64,
    span: usize,
    columns: Option<Vec<f64>>,
}

/// 生成计划。`cards` / `boards` 是**当前板**的活实体；`heights` 是卡 id → 实测高度。
pub fn plan(
    cards: &[Card],
    boards: &[Board],
    board_id: &str,
    heights: &HashMap<String, f64>,
    opts: &TidyOptions,
) -> TidyPlan {
    // ---- 页头 ----
    let mut shelf_boards: Vec<&Board> = boards
        .iter()
        .filter(|b| b.deleted_at.is_none() && b.parent_id.as_deref() == Some(board_id))
        .collect();
    shelf_boards.sort_by(|a, b| {
        a.sort_order
            .cmp(&b.sort_order)
            .then_with(|| a.created_at.cmp(&b.created_at))
            .then_with(|| a.id.cmp(&b.id))
    });
    let columns = choose_columns(opts);
    let width = page_width(columns, opts);

    let mut card_plans: Vec<CardPlan> = Vec::new();
    let mut board_plans: Vec<BoardPlan> = Vec::new();
    let mut cursor_x = opts.margin;
    let mut row = 0usize;
    let mut any_shelf = false;
    for b in &shelf_boards {
        let item_w = BOARD_W;
        let mut x = ceil10(cursor_x);
        if any_shelf && x + item_w > opts.margin + width + 1e-6 {
            row += 1;
            x = opts.margin;
        }
        let y = opts.margin + row as f64 * SHELF_ROW_PITCH;
        board_plans.push(BoardPlan { id: b.id.clone(), x, y });
        cursor_x = x + item_w + opts.gap;
        any_shelf = true;
    }
    let shelf_bottom = if any_shelf {
        opts.margin + row as f64 * SHELF_ROW_PITCH + BOARD_H
    } else {
        0.0
    };
    let y0 = if any_shelf { ceil10(shelf_bottom) } else { opts.margin };

    // ---- 卡片流 ----
    let mut flow: Vec<&Card> = cards.iter().filter(|c| c.deleted_at.is_none()).collect();
    flow.sort_by(|a, b| a.created_at.cmp(&b.created_at).then_with(|| a.id.cmp(&b.id)));

    let mut targets: HashMap<String, WidthTarget> = HashMap::new();
    if opts.resize {
        for c in &flow {
            let w = effective_width(c);
            if let Some(t) = target_for(c, w, columns, opts) {
                targets.insert(c.id.clone(), t);
            }
        }
    }

    let mut heights_cols = vec![y0; columns];
    for c in flow {
        let original_w = effective_width(c);
        let target = targets.remove(&c.id);
        let w_eff = target.as_ref().map_or(original_w, |t| t.width);
        let h = height_of(c, heights);
        let span = target
            .as_ref()
            .map_or_else(|| span_for(w_eff, columns, width, opts), |t| t.span);
        let full = span >= 3 || w_eff > width + 1e-6;

        let (x, y) = if full {
            let y = ceil10(max_of(&heights_cols));
            let next = ceil10(y + h + opts.gap);
            for v in heights_cols.iter_mut() {
                *v = next;
            }
            (opts.margin, y)
        } else {
            let (i, top) = best_span(&heights_cols, span);
            let y = ceil10(top);
            let next = ceil10(y + h + opts.gap);
            for v in heights_cols.iter_mut().skip(i).take(span) {
                *v = next;
            }
            (opts.margin + i as f64 * (opts.column_w + opts.gap), y)
        };

        let (w, columns) = match target {
            Some(t) if c.kind == CardKind::Table => (None, t.columns),
            Some(t) => (Some(t.width), None),
            None => (None, None),
        };
        card_plans.push(CardPlan {
            id: c.id.clone(),
            x,
            y,
            w,
            columns,
            h: Some(h),
        });
    }

    TidyPlan {
        cards: card_plans,
        boards: board_plans,
        columns,
        width,
    }
}

/// 卡片的有效宽（Table 是列宽和，不是 `cards.w`）。
pub fn effective_width(c: &Card) -> f64 {
    if c.kind == CardKind::Table {
        table::card_width_from_value(&c.data)
    } else {
        c.w.unwrap_or_else(|| card_default_w(c.kind))
    }
}

/// 列数：2-4 中最大的、能让页面总宽不超过 `viewport + h_max` 的那个。
pub fn choose_columns(opts: &TidyOptions) -> usize {
    let max = opts.max_cols.clamp(2, MAX_COLS);
    let mut best = 2;
    for k in 2..=max {
        let total = k as f64 * opts.column_w + (k.saturating_sub(1)) as f64 * opts.gap + 2.0 * opts.margin;
        if total <= opts.viewport_w + opts.h_max + 1e-6 {
            best = k;
        }
    }
    best
}

pub fn page_width(columns: usize, opts: &TidyOptions) -> f64 {
    columns as f64 * opts.column_w + columns.saturating_sub(1) as f64 * opts.gap
}

fn ceil10(v: f64) -> f64 {
    (v / GRID).ceil() * GRID
}

fn height_of(c: &Card, heights: &HashMap<String, f64>) -> f64 {
    heights
        .get(&c.id)
        .copied()
        .filter(|h| h.is_finite() && *h > 0.0)
        .or_else(|| c.h.filter(|h| h.is_finite() && *h > 0.0))
        .unwrap_or(UNMEASURED_H)
}

fn max_of(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}

fn best_span(heights: &[f64], span: usize) -> (usize, f64) {
    let mut best_i = 0;
    let mut best = f64::INFINITY;
    for i in 0..=heights.len().saturating_sub(span) {
        let top = heights[i..i + span].iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if top < best {
            best = top;
            best_i = i;
        }
    }
    (best_i, best)
}

fn span_for(w: f64, columns: usize, page_w: f64, opts: &TidyOptions) -> usize {
    if w > page_w + 1e-6 {
        return columns;
    }
    let raw = ((w + opts.gap) / (opts.column_w + opts.gap)).ceil();
    (raw as usize).clamp(1, columns)
}

fn target_for(c: &Card, w: f64, columns: usize, opts: &TidyOptions) -> Option<WidthTarget> {
    if !(w.is_finite() && w > 0.0) {
        return None;
    }
    let budget = 0.2 * w;
    let spans: Vec<f64> = (1..=columns)
        .map(|s| s as f64 * opts.column_w + s.saturating_sub(1) as f64 * opts.gap)
        .collect();
    let next = spans.iter().copied().find(|s| *s >= w - 1e-6);
    let prev = spans.iter().copied().rev().find(|s| *s <= w + 1e-6);
    let try_span = |s: f64| -> Option<WidthTarget> {
        if (s - w).abs() <= 1e-6 {
            return None;
        }
        let min = card_min_w(c.kind);
        // 普通卡最大 1200；table 的卡宽是列宽和，列数多时可以更宽（由 scale 自己校验）。
        if s < min - 1e-6 || (c.kind != CardKind::Table && s > 1200.0 + 1e-6) {
            return None;
        }
        if c.kind == CardKind::Table {
            let cols = table::scale_columns_to_width(&c.data, s)?;
            Some(WidthTarget {
                width: s,
                span: span_index(s, opts),
                columns: Some(cols),
            })
        } else {
            Some(WidthTarget {
                width: s,
                span: span_index(s, opts),
                columns: None,
            })
        }
    };
    if let Some(s) = next
        && s - w <= budget + 1e-6
        && let Some(t) = try_span(s)
    {
        return Some(t);
    }
    if let Some(s) = prev
        && w - s <= budget + 1e-6
    {
        return try_span(s);
    }
    // **超过单列、却没落在任何档位**的宽卡（如 440）：落到**最近的列宽档位**。
    // 不保留原宽：否则它占 2 列却只画 440，卡片右边到下一列之间留下大缝
    // （2026-11 用户报的 Note board：440 宽的卡占 col2-3，第三张卡被排到 col4）。
    // 440 → 320（单列，差 120）；500 → 660（双列，差 160）；单列内的窄卡（200）保持原宽。
    if w > opts.column_w + 1e-6 {
        let nearest = spans
            .iter()
            .copied()
            .filter(|s| *s >= card_min_w(c.kind) - 1e-6)
            .min_by(|a, b| {
                (a - w)
                    .abs()
                    .partial_cmp(&(b - w).abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            });
        return nearest.and_then(try_span);
    }
    None
}

fn span_index(width: f64, opts: &TidyOptions) -> usize {
    let raw = ((width + opts.gap) / (opts.column_w + opts.gap)).ceil();
    (raw as usize).clamp(1, MAX_COLS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn card(id: &str, kind: CardKind, w: Option<f64>, created_at: i64) -> Card {
        Card {
            id: id.into(),
            board_id: "b".into(),
            kind,
            x: 0.0,
            y: 0.0,
            w,
            h: Some(120.0),
            color: None,
            z_index: 0,
            data: json!({}),
            deleted_at: None,
            created_at,
            updated_at: created_at,
        }
    }

    fn opts() -> TidyOptions {
        TidyOptions::app(1280.0, H_MAX)
    }

    #[test]
    fn columns_are_two_to_four_and_follow_viewport() {
        assert_eq!(choose_columns(&TidyOptions::app(700.0, H_MAX)), 2);
        assert_eq!(choose_columns(&TidyOptions::app(1024.0, H_MAX)), 3);
        assert_eq!(
            choose_columns(&TidyOptions::app(1208.0, H_MAX)),
            4,
            "1280 窗口去掉 sidebar 后是 4 列"
        );
        assert_eq!(choose_columns(&TidyOptions::app(1280.0, H_MAX)), 4);
        assert_eq!(choose_columns(&TidyOptions::app(1600.0, H_MAX)), 4, "最多 4 列");
        assert_eq!(choose_columns(&TidyOptions::app(1920.0, H_MAX)), 4);
    }

    #[test]
    fn target_widths_snap_inside_twenty_percent_or_nearest_span() {
        let cards = vec![
            card("n300", CardKind::Note, Some(300.0), 1),
            card("n340", CardKind::Note, Some(340.0), 2),
            card("n200", CardKind::Note, Some(200.0), 3),
            card("n500", CardKind::Note, Some(500.0), 4),
            card("n440", CardKind::Note, Some(440.0), 5),
        ];
        // note 340 -> 320；note 300 -> 320；200 保持；440 就近落 320（单列），500 落 660（双列）。
        let o = opts();
        let h = HashMap::new();
        let p = plan(&cards, &[], "b", &h, &o);
        let by = |id: &str| p.cards.iter().find(|c| c.id == id).unwrap();
        assert_eq!(by("n300").w, Some(320.0));
        assert_eq!(by("n340").w, Some(320.0));
        assert_eq!(by("n200").w, None);
        assert_eq!(by("n500").w, Some(660.0));
        assert_eq!(by("n440").w, Some(320.0));
    }

    #[test]
    fn shelf_puts_boards_before_cards() {
        let boards = vec![Board {
            id: "bd".into(),
            name: "Board".into(),
            parent_id: Some("b".into()),
            x: Some(500.0),
            y: Some(500.0),
            w: None,
            deleted_at: None,
            sort_order: 0,
            created_at: 1,
            updated_at: 1,
            color: None,
            locked: false,
            pinned: false,
            pinned_at: None,
            dock_order: None,
            z: 0.0,
            icon: None,
            canvas_bg: None,
            show_dot_grid: true,
            grid_style: None,
            canvas_zoom: None,
            canvas_pan_x: None,
            canvas_pan_y: None,
            card_count: None,
        }];
        let note = card("n", CardKind::Note, Some(300.0), 2);
        let p = plan(&[note], &boards, "b", &HashMap::new(), &TidyOptions::app(1280.0, H_MAX));
        let bd = p.boards.iter().find(|b| b.id == "bd").unwrap();
        let np = p.cards.iter().find(|c| c.id == "n").unwrap();
        assert_eq!((bd.x, bd.y), (20.0, 20.0));
        assert_eq!(np.x, 20.0, "没有页头项时卡片从左边距开始");
        assert!(np.y >= 120.0, "卡片必须从页头下方开始：{}", np.y);
    }

    #[test]
    fn table_width_is_scaled_through_columns() {
        let mut c = card("t", CardKind::Table, None, 1);
        c.data = json!({
            "columns": [{ "width": 100.0 }, { "width": 100.0 }, { "width": 100.0 }],
            "rows": [{ "cells": [{ "value": "a" }, { "value": "b" }, { "value": "c" }] }]
        });
        let p = plan(&[c], &[], "b", &HashMap::new(), &TidyOptions::app(1280.0, H_MAX));
        let cp = &p.cards[0];
        assert_eq!(cp.w, None, "table 不写 cards.w");
        let cols = cp.columns.as_ref().unwrap();
        assert!((cols.iter().sum::<f64>() - 320.0).abs() < 1e-6);
    }

    #[test]
    fn mixed_kinds_follow_the_same_span_rules() {
        let mut draw = card("draw", CardKind::Draw, Some(400.0), 3);
        draw.data = json!({ "w": 400.0, "h": 200.0, "strokes": [] });
        let wide = card("wide", CardKind::Note, Some(1000.0), 4);
        let cards = vec![
            draw,
            wide,
            card("n300", CardKind::Note, Some(300.0), 5),
            card("n200", CardKind::Note, Some(200.0), 6),
        ];
        let p = plan(&cards, &[], "b", &HashMap::new(), &TidyOptions::app(1600.0, H_MAX));
        let by = |id: &str| p.cards.iter().find(|c| c.id == id).unwrap();
        assert_eq!(by("draw").w, Some(320.0), "400 -> 320 (-20%)");
        assert_eq!(by("wide").w, None, "1000 正好 span 3");
        assert_eq!(by("n300").w, Some(320.0));
        assert_eq!(by("n200").w, None);
        for c in &p.cards {
            assert!((c.x / 10.0).fract().abs() < 1e-6, "x not snapped: {c:?}");
            assert!((c.y / 10.0).fract().abs() < 1e-6, "y not snapped: {c:?}");
        }
    }
}
