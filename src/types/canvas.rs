//! 画布参考线样式、子画板图标尺寸与共享宽度常量。

/// **画布参考线样式**：三态（关 / 点阵 / 方格纸），三者互斥；方格纸细线 0.5px、粗线 1px。
///
/// **唯一权威是 `boards.grid_style`**；布尔列 `show_dot_grid` 只是派生镜像（老客户端与还没升级的 `.oink` 仍读它，见 [`CanvasGrid::legacy_flag`]）。读侧一律走画布仓的 `Board::grid`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CanvasGrid {
    /// 关（不画任何参考线）
    Off,
    /// 点阵（10px 一颗灰点；`oink-canvas/ui/style/tailwind.css` 的 `.canvas-dots`）
    Dots,
    /// 方格纸（细 0.5px @20px + 粗 1px @100px；见 `oink-canvas/ui/src/types/board.rs` 的 `GRAPH_CELL`）
    Graph,
}

impl CanvasGrid {
    /// 三态清单（菜单遍历 / 单测钉住用）。
    pub const ALL: [CanvasGrid; 3] = [CanvasGrid::Off, CanvasGrid::Dots, CanvasGrid::Graph];

    /// 落库取值：`Off` → `None`（**不写值**就是关），其余两个是稳定字符串。
    pub fn as_str(self) -> Option<&'static str> {
        match self {
            CanvasGrid::Off => None,
            CanvasGrid::Dots => Some("dots"),
            CanvasGrid::Graph => Some("graph"),
        }
    }

    /// 字符串 → 样式：**认不出的一律当"关"**（老数据/脏值不该让画板长出一层看不懂的网格）。
    pub fn from_name(s: &str) -> Self {
        match s {
            "dots" => CanvasGrid::Dots,
            "graph" => CanvasGrid::Graph,
            _ => CanvasGrid::Off,
        }
    }

    /// 布尔列 → 样式（回填、以及"没有 `grid_style` 的 `.oink`"都走这条）。
    pub fn from_legacy(show_dot_grid: bool) -> Self {
        if show_dot_grid {
            CanvasGrid::Dots
        } else {
            CanvasGrid::Off
        }
    }

    /// **"权威列 + 布尔回退"这条读规则的唯一实现**：非空 `grid_style` 认它（认不出 → 关，不猜）；缺失/空 → 回退布尔列（还没回填的行、没有 `grid_style` 的 `.oink`）。
    ///
    /// **两处共用**：`oink-canvas/ui/src/types/board.rs` 的 `Board::grid` 与 `oink-canvas/ui/src/share.rs` 的 `ImportBoardMeta::grid`（那块板还没落库，只有一份 JSON），别在任一处手抄这条 if-else。
    pub fn resolve(style: Option<&str>, show_dot_grid: bool) -> Self {
        match style {
            Some(s) if !s.is_empty() => Self::from_name(s),
            _ => Self::from_legacy(show_dot_grid),
        }
    }

    /// 派生镜像：写库时同步给 `show_dot_grid` 的值。
    /// **只有点阵算"有点阵"**，方格纸对老客户端退化成"没网格"（它们画不出方格纸），
    /// 这比让它们画出一层错误的点阵要好。
    pub fn legacy_flag(self) -> bool {
        matches!(self, CanvasGrid::Dots)
    }
}

/// **子画板图标的占位尺寸**（图标 64×64 + 名字区按 96 高估算），画布包围盒/世界大小的口径。
pub const BOARD_ICON_W: f64 = 64.0;
pub const BOARD_ICON_H: f64 = 96.0;

pub use crate::geometry::DEFAULT_CARD_W;

/// group 容器默认宽（比普通卡宽 20px：成员区要容下 300 的成员卡而不显得局促）。
pub const GROUP_DEFAULT_W: f64 = 340.0;
