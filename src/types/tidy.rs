//! **自动整理（Tidy up）的共享参数与列数算术**：`TidyOptions`、列数选择与页面宽度。
//!
//! 完整的放置算法（页头 + 跨列瀑布流 + 宽度吸附）依赖画布视图模型 `Card` / `Board`，住画布仓
//! （`ui/src/types/tidy.rs`）；core 的 MCP `tidy_board` 没有视图模型，但**必须与 app 用同一套
//! 页宽/列数口径**，只用这里的服务端分支（`TidyOptions::server` / `choose_columns` / `page_width`）
//! 在本模块重算位置（规格 `docs/features/36-auto-layout.md`）。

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
/// 高度兜底；与 `store::UNMEASURED_CARD_H` 同值，但 protocol 不能依赖画布 store。
pub const UNMEASURED_H: f64 = 320.0;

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

#[cfg(test)]
mod tests {
    use super::*;

    /// 服务端 `tidy_board` 与 app 共用这一份列数算法：数值别改（改了服务端排出来的页宽就漂）。
    #[test]
    fn choose_columns_follows_the_viewport_band() {
        assert_eq!(choose_columns(&TidyOptions::app(700.0, H_MAX)), 2);
        assert_eq!(choose_columns(&TidyOptions::app(1024.0, H_MAX)), 3);
        assert_eq!(choose_columns(&TidyOptions::app(1208.0, H_MAX)), 4);
        assert_eq!(choose_columns(&TidyOptions::app(1920.0, H_MAX)), 4, "最多 4 列");
        // 服务端分支：固定 1280 页面
        assert_eq!(choose_columns(&TidyOptions::server(COLUMN_W)), 4);
    }

    #[test]
    fn page_width_is_columns_plus_gaps() {
        let opts = TidyOptions::app(1280.0, H_MAX);
        assert_eq!(page_width(2, &opts), 2.0 * COLUMN_W + GAP);
        assert_eq!(page_width(4, &opts), 4.0 * COLUMN_W + 3.0 * GAP);
    }
}
