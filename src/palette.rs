//! 卡片 / 画板 / 画布背景色板的唯一表（12 格、6×2）；所有消费点都从这里取，不要另写色表。
//! 取值与视觉见 `oink-canvas/docs/contract/tokens/visual-tokens.md`。

/// 一个色板项：同一颜色在各消费点的口径 + 是否为深色底。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swatch {
    /// 卡片 `color` 字段取值（黑 = `"black"`）。
    pub card_token: &'static str,
    /// 画布 `canvas_bg` 取值（黑 = `"ink"`）。
    pub canvas_token: &'static str,
    /// 色块可访问名（`aria-label`）的字典键；不得直接把 token 当可访问名（`oink-canvas/docs/contract/ui/wording.md §9`）。
    pub a11y_key: &'static str,
    /// 卡片背景 class（`oink-canvas/ui/src/cards/mod.rs` 的 `card_color_class`）。
    pub card_class: &'static str,
    /// 侧栏 Color 面板色块 class（`.menu-swatch`；白块不描边）。
    pub menu_class: &'static str,
    /// 画布菜单色块 class（`.canvas-swatch`；白块描边，与侧栏刻意不同）。
    pub canvas_menu_class: &'static str,
    /// 画布背景 CSS 值（`Store::canvas_bg_css`）。
    pub canvas_css: &'static str,
    /// 深色底（黑 / zinc-500 / zinc-700）：卡片加 `card-tinted`、sidebar 走 `.sidebar--dark`。
    pub dark: bool,
    /// 第 12 格「默认 / 清除」：不是颜色，点击写 `None`。
    pub default: bool,
}

impl Swatch {
    /// 判据只有这里一处（[`TRANSPARENT_TOKEN`]）；面板画棋盘格，别在菜单/侧栏硬写字符串。
    pub fn is_transparent(&self) -> bool {
        self.card_token == TRANSPARENT_TOKEN
    }

    pub fn is_default(&self) -> bool {
        self.default
    }
}

/// 只给画笔用的三格（橙 / 紫 / 蓝绿）：draw 的 11 色里有，卡面色板不提供。
const DRAW_ONLY_SWATCHES: [Swatch; 3] = [
    Swatch {
        card_token: "orange",
        canvas_token: "orange",
        a11y_key: "color.orange",
        card_class: "bg-orange",
        menu_class: "bg-orange",
        canvas_menu_class: "bg-orange",
        canvas_css: "var(--color-orange)",
        dark: false,
        default: false,
    },
    Swatch {
        card_token: "purple",
        canvas_token: "purple",
        a11y_key: "color.purple",
        card_class: "bg-purple",
        menu_class: "bg-purple",
        canvas_menu_class: "bg-purple",
        canvas_css: "var(--color-purple)",
        dark: false,
        default: false,
    },
    Swatch {
        card_token: "teal",
        canvas_token: "teal",
        a11y_key: "color.teal",
        card_class: "bg-teal",
        menu_class: "bg-teal",
        canvas_menu_class: "bg-teal",
        canvas_css: "var(--color-teal)",
        dark: false,
        default: false,
    },
];
/// 色板唯一表，顺序 = 菜单里色块的 DOM 顺序（6 列 × 2 行；第 12 格是「默认/清除」）。
/// 每行被 `src/palette/tests.rs::swatch_table_is_pinned_verbatim` 逐字钉住；「自定义」不在表里，
/// 表外的旧 token 不再兼容，按 surface 渲染。
pub const SWATCHES: [Swatch; 12] = [
    // ① 透明：真的不填色，不兼职「白」。
    Swatch {
        card_token: "transparent",
        canvas_token: "transparent",
        a11y_key: "color.transparent",
        card_class: "bg-transparent",
        menu_class: "swatch-checker",
        canvas_menu_class: "swatch-checker",
        canvas_css: "transparent",
        dark: false,
        default: false,
    },
    // ② Surface：主题表面色。
    Swatch {
        card_token: "white",
        canvas_token: "white",
        a11y_key: "color.white",
        card_class: "bg-surface",
        menu_class: "bg-surface",
        canvas_menu_class: "bg-surface",
        canvas_css: "var(--surface-background)",
        dark: false,
        default: false,
    },
    // ③ 黑：卡片 token `black` / 画布 token `ink`。
    Swatch {
        card_token: "black",
        canvas_token: "ink",
        a11y_key: "color.black",
        card_class: "bg-black",
        menu_class: "bg-black",
        canvas_menu_class: "bg-black",
        canvas_css: "var(--color-black)",
        dark: true,
        default: false,
    },
    // ④ 浅灰：固定 `#f3f4f6`。
    Swatch {
        card_token: "light-gray",
        canvas_token: "light-gray",
        a11y_key: "color.lightGray",
        card_class: "bg-oink-gray-100",
        menu_class: "bg-oink-gray-100",
        canvas_menu_class: "bg-oink-gray-100",
        canvas_css: "#f3f4f6",
        dark: false,
        default: false,
    },
    // ⑤ 灰：复用旧 `gray` token（#d4d4d4）。
    Swatch {
        card_token: "gray",
        canvas_token: "gray",
        a11y_key: "color.gray",
        card_class: "bg-gray",
        menu_class: "bg-gray",
        canvas_menu_class: "bg-gray",
        canvas_css: "var(--color-gray)",
        dark: false,
        default: false,
    },
    // ⑥ zinc-500。
    Swatch {
        card_token: "zinc-500",
        canvas_token: "zinc-500",
        a11y_key: "color.zinc500",
        card_class: "bg-oink-zinc-500",
        menu_class: "bg-oink-zinc-500",
        canvas_menu_class: "bg-oink-zinc-500",
        canvas_css: "#71717a",
        dark: true,
        default: false,
    },
    // ⑦ zinc-700。
    Swatch {
        card_token: "zinc-700",
        canvas_token: "zinc-700",
        a11y_key: "color.zinc700",
        card_class: "bg-oink-zinc-700",
        menu_class: "bg-oink-zinc-700",
        canvas_menu_class: "bg-oink-zinc-700",
        canvas_css: "#3f3f46",
        dark: true,
        default: false,
    },
    // ⑧ 红 / ⑨ 绿 / ⑩ 蓝 / ⑪ 黄：四个固定彩色。
    Swatch {
        card_token: "red",
        canvas_token: "red",
        a11y_key: "color.red",
        card_class: "bg-red",
        menu_class: "bg-red",
        canvas_menu_class: "bg-red",
        canvas_css: "var(--color-red)",
        dark: false,
        default: false,
    },
    Swatch {
        card_token: "green",
        canvas_token: "green",
        a11y_key: "color.green",
        card_class: "bg-green",
        menu_class: "bg-green",
        canvas_menu_class: "bg-green",
        canvas_css: "var(--color-green)",
        dark: false,
        default: false,
    },
    Swatch {
        card_token: "blue",
        canvas_token: "blue",
        a11y_key: "color.blue",
        card_class: "bg-blue",
        menu_class: "bg-blue",
        canvas_menu_class: "bg-blue",
        canvas_css: "var(--color-blue)",
        dark: false,
        default: false,
    },
    Swatch {
        card_token: "yellow",
        canvas_token: "yellow",
        a11y_key: "color.yellow",
        card_class: "bg-yellow",
        menu_class: "bg-yellow",
        canvas_menu_class: "bg-yellow",
        canvas_css: "var(--color-yellow)",
        dark: false,
        default: false,
    },
    // ⑫ 默认 / 清除：不是颜色，点击写 `None`。
    Swatch {
        card_token: "default",
        canvas_token: "default",
        a11y_key: "color.default",
        card_class: "swatch-default",
        menu_class: "swatch-default",
        canvas_menu_class: "swatch-default",
        canvas_css: "",
        dark: false,
        default: true,
    },
];

/// 绘画笔迹专用 11 色（`draw::STROKE_COLORS`），不跟主色板缩减。
pub fn draw_swatches() -> Vec<&'static Swatch> {
    crate::draw::STROKE_COLORS
        .iter()
        .filter_map(|t| {
            SWATCHES
                .iter()
                .chain(DRAW_ONLY_SWATCHES.iter())
                .find(|s| s.card_token == *t)
        })
        .collect()
}

/// 透明格的 token；`cyan` / `pink` 不在色板里，但存量兜底仍能读回（`oink-canvas/ui/src/cards/mod.rs` 的 `card_color_class`）。
pub const TRANSPARENT_TOKEN: &str = "transparent";

/// 按卡片 `color` 查表；表外的存量值由调用点兜底。
pub fn by_card_token(token: &str) -> Option<&'static Swatch> {
    SWATCHES.iter().find(|s| s.card_token == token)
}

// ── 自定义颜色（`#rrggbb`）────────────────────────────────────────────────────────────
// 自定义色直接存 `#rrggbb`，与 token 共用 `color` / `boards.canvas_bg` 字段（不新增字段、不动 schema）。
// 渲染分工：token 查表得 class；自定义色走 inline `background-color`，分派只在 [`custom_bg`]。

/// 自定义色的唯一写法：`#` + 6 位十六进制；大小写都认。3 位简写 / 8 位 alpha / 函数式颜色不接受。
pub fn is_custom_hex(v: &str) -> bool {
    let b = v.as_bytes();
    b.len() == 7 && b[0] == b'#' && b[1..].iter().all(u8::is_ascii_hexdigit)
}

/// 写入口规范化：接受 `#RRGGBB`，返回小写；其它一律 `None`。存的一律小写。
pub fn normalize_custom_hex(v: &str) -> Option<String> {
    let t = v.trim();
    is_custom_hex(t).then(|| t.to_ascii_lowercase())
}

/// sRGB 相对亮度（WCAG 2.x 口径）。解析不了 → `None`。
fn relative_luminance(value: &str) -> Option<f64> {
    let hex = normalize_luminance_color(value)?;
    let chan = |i: usize| {
        let raw = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()? as f64 / 255.0;
        Some(if raw <= 0.039_28 {
            raw / 12.92
        } else {
            ((raw + 0.055) / 1.055).powf(2.4)
        })
    };
    Some(0.2126 * chan(0)? + 0.7152 * chan(1)? + 0.0722 * chan(2)?)
}

/// 亮度判据接受 `#rgb` / `#rrggbb` / `rgb(...)` / `black` / `white`；统一成 6 位 hex。
fn normalize_luminance_color(value: &str) -> Option<String> {
    let v = value.trim().to_ascii_lowercase();
    if let Some(rest) = v.strip_prefix('#') {
        let hex = match rest.len() {
            3 => rest.chars().flat_map(|c| [c, c]).collect(),
            6 => rest.to_string(),
            _ => return None,
        };
        return hex.chars().all(|c| c.is_ascii_hexdigit()).then_some(hex);
    }
    if v == "black" {
        return Some("000000".to_string());
    }
    if v == "white" {
        return Some("ffffff".to_string());
    }
    let inner = v.strip_prefix("rgb(").or_else(|| v.strip_prefix("rgba("))?;
    let inner = inner.strip_suffix(')')?;
    let nums: Vec<&str> = inner
        .split([',', ' ', '/'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if nums.len() < 3 {
        return None;
    }
    let mut hex = String::new();
    for n in &nums[..3] {
        let (raw, percent) = match n.strip_suffix('%') {
            Some(v) => (v, true),
            None => (*n, false),
        };
        let x: f64 = raw.parse().ok()?;
        let b = if percent { x * 2.55 } else { x };
        if !(0.0..=255.0).contains(&b) {
            return None;
        }
        hex.push_str(&format!("{:02x}", b.round() as u8));
    }
    Some(hex)
}

/// 自定义色是否配浅色文字（深底 → `card-tinted` 白字）。阈值 0.22 取在白字 4.5:1（L ≤ 0.183）
/// 与正文色 4.5:1（L ≥ 0.25）之间；token 不走这里，表里的 `dark` 列是人工挑的。
pub fn prefers_light_text(hex: &str) -> bool {
    relative_luminance(hex).is_some_and(|l| l < 0.22)
}

/// 自定义色 → `Some("#rrggbb")`；token / 存量值 / 未知值 → `None`（底色由 class 给）。
pub fn custom_bg(color: &Option<String>) -> Option<String> {
    color.as_deref().filter(|c| is_custom_hex(c)).map(str::to_string)
}

/// 自定义色的 `background-color` 内联样式串；非自定义色返回空串。
/// 只认自定义色，别拿它当「任意色 → CSS」用（那条是 [`swatch_fill`] / [`group_body_css`]）。
pub fn custom_bg_style(color: &Option<String>) -> String {
    custom_bg(color).map(|c| inline_bg(&c)).unwrap_or_default()
}

/// 把一个 CSS 颜色值包成 `background-color:<css>`；手上已有值（token 或自定义色）时用这条。
pub fn inline_bg(css: &str) -> String {
    format!("background-color:{css}")
}

/// 按画布 `canvas_bg` 查表；表外的存量值由调用点兜底。
pub fn by_canvas_token(token: &str) -> Option<&'static Swatch> {
    SWATCHES.iter().find(|s| s.canvas_token == token)
}

/// 颜色目标的口径（不含 id）：决定没设过颜色时默认亮哪一枚、按「白」写什么。
/// 唯一出处；带 id 的那一半在 `oink-canvas/ui/src/store/color.rs` 的 `ColorTarget`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorKind {
    /// 画板封面底色（`boards.color`）。
    Board,
    /// group 成员区底色（`cards.color`；`None` = 用缺省浅灰）。
    GroupBody,
    /// 普通卡片背景色（`cards.color`；`None` = 白卡）。
    Card,
    /// 默认透明底的卡片（draw 笔迹卡、image 卡）：`None` 真的不填色，选「白」写显式 `"white"`。
    TransparentCard,
}

impl ColorKind {
    /// 没设过颜色时的实际缺省色（供取色器初始值/工具栏底色；色板选中态是「默认/清除」格）。
    /// 画板封面缺省 = `--board-cover-background-default`，不在色板里；其余三档对应表里的浅灰 / 白 / 透明。
    pub fn default_token(self) -> &'static str {
        match self {
            ColorKind::Board => "",
            ColorKind::GroupBody => "light-gray",
            ColorKind::Card => "white",
            ColorKind::TransparentCard => TRANSPARENT_TOKEN,
        }
    }

    /// 「白」那一格按下写什么：画板封面 / group 内容区 / 透明卡写 `"white"`；普通卡片 `None`（清空）。
    /// 白是真白，不是 `transparent`；透明另有自己那一格。
    pub fn white_token(self) -> Option<&'static str> {
        match self {
            ColorKind::Board | ColorKind::GroupBody | ColorKind::TransparentCard => Some("white"),
            ColorKind::Card => None,
        }
    }
}

/// 卡片 `color` 是否深色底：token 取表里的 `dark` 列，自定义色按亮度判；深色卡正文切白（`card-tinted`）。
pub fn is_dark_card(color: &Option<String>) -> bool {
    let Some(c) = color.as_deref() else {
        return false;
    };
    match by_card_token(c) {
        Some(sw) => sw.dark,
        None => prefers_light_text(c),
    }
}

/// 卡片 `color` 是否浅色底：色板里除白/黑/透明之外的格子与浅色自定义色。
/// 浅底卡在 Dark 主题下转深字（`.card-tinted-light`）；`white` 与 `transparent` 由主题决定，不在这里判。
pub fn is_light_card(color: &Option<String>) -> bool {
    let Some(c) = color.as_deref() else {
        return false;
    };
    match by_card_token(c) {
        Some(sw) => !sw.dark && sw.card_token != "white" && sw.card_token != TRANSPARENT_TOKEN,
        None => !prefers_light_text(c),
    }
}

/// 画布底色是否深色（与 [`is_dark_card`] 同口径、走画布列，自定义色按亮度）。
/// 侧栏背景跟随画布底色，深色底整体反白（`.sidebar--dark`）。
pub fn is_dark_canvas(bg: &Option<String>) -> bool {
    let Some(c) = bg.as_deref() else {
        return false;
    };
    match by_canvas_token(c) {
        Some(sw) => sw.dark,
        None => prefers_light_text(c),
    }
}

/// 方格纸细线/粗线与画布底色的混合比例（6% 黑/白）。
pub const GRAPH_LINE_MIX_PERCENT: u8 = 6;
/// header / sidebar / 右键菜单分割线的同族混合比例（定为 15%）。
pub const SIDEBAR_DIVIDER_MIX_PERCENT: u8 = 15;

/// 分割线的固定混色规则：底色 85% + 15% 黑/白；不复用 `canvas_line_mix` 的纯黑特判。
pub fn divider_line_mix(base_css: &str, dark: bool) -> String {
    format!(
        "color-mix(in oklab, {base_css} {}%, {})",
        100 - SIDEBAR_DIVIDER_MIX_PERCENT,
        if dark { "white" } else { "black" }
    )
}

/// 已知具体背景色时的分割线色：先按亮度判断方向，再走 [`divider_line_mix`]。
pub fn divider_line_mix_for_background(base_css: &str) -> String {
    divider_line_mix(base_css, prefers_light_text(base_css))
}

/// sidebar 分割线：使用 sidebar 自己的底色走 [`divider_line_mix`]。
pub fn sidebar_line_mix(sidebar_css: &str, dark: bool) -> String {
    divider_line_mix(sidebar_css, dark)
}

/// 画布底色的混合线颜色（graph paper 使用）：底色 `100 - other_percent`% + 黑/白 `other_percent`%。
/// 透明底以 `--canvas-background` 为基色，纯黑以 `--fill-color-dark` 为基色（否则线看不见）。
pub fn canvas_line_mix(canvas_css: &str, dark: bool, other_percent: u8) -> String {
    let other = other_percent.min(100);
    let base = if canvas_css == "transparent" {
        "var(--canvas-background)"
    } else if canvas_css == "var(--color-black)" || canvas_css.eq_ignore_ascii_case("#000000") {
        "var(--fill-color-dark)"
    } else {
        canvas_css
    };
    format!(
        "color-mix(in oklab, {base} {}%, {})",
        100 - other,
        if dark { "white" } else { "black" }
    )
}

/// 写入口合法性判据（REST `/ops`、画板路由、MCP 的 `style_color` 共用这一条）：
/// 合法 = 色板 token（卡片列或画布列）或自定义 `#rrggbb`。表外值（`cyan` / `pink` / 画笔色）只是读得回来的老数据；
/// 导入 `.oink` / 单卡交换不走这里，没见过的值按默认色渲染，不让整次导入失败。
pub fn is_writable_color(v: &str) -> bool {
    SWATCHES
        .iter()
        .any(|s| !s.is_default() && (s.card_token == v || s.canvas_token == v))
        || is_custom_hex(v)
}

/// 侧栏 Color 按钮里「当前颜色」小色块的 SVG `fill`，口径与面板里被圈住的那一枚一致。
/// `None` → `default_token`；取表里的 `canvas_css`（只走 token，不写字面色值）。例外是「白」：按钮底色是灰板，
/// 透明会被看成没有色块，故画一块白（`--surface-background`）。表外值按白兜底。
pub fn swatch_fill(color: Option<&str>, default_token: &str) -> String {
    const WHITE: &str = "var(--surface-background)";
    match color.unwrap_or(default_token) {
        // 透明没有填充；显示给用户的地方要同时看 `is_transparent` 走棋盘格，否则会看成没有色块。
        "transparent" => "transparent".to_string(),
        c if is_custom_hex(c) => c.to_ascii_lowercase(),
        token => by_card_token(token).map(|s| s.canvas_css).unwrap_or(WHITE).to_string(),
    }
}

/// 画板封面 Color 工具小色块的填充值：缺省是 `--board-cover-background-default`（不在色板里），
/// 显式颜色走 [`swatch_fill`]。面板取色器与卡面 glyph 必须用同一份实际底色。
pub fn board_cover_fill(color: Option<&str>) -> String {
    match color {
        None => "var(--board-cover-background-default)".to_string(),
        Some(c) => swatch_fill(Some(c), "gray"),
    }
}

/// group 内容区底色的 CSS 值（`oink-canvas/ui/src/groups.rs` 写 inline `background-color`）：`None` = 不动，
/// 白 = `var(--surface-background)`。走 inline 是因为 `.group-body` 的 `bg-sidebar-background` 压过 utility。
/// 取值与 [`swatch_fill`] 同口径，工具按钮小色块与内容区颜色必然一致。
pub fn group_body_css(color: &Option<String>) -> Option<String> {
    let c = color.as_deref()?;
    Some(match c {
        // 「透明」= 这一层不刷（露出 `.group-card` 白底），与「白」语义不同。
        "transparent" => "transparent".to_string(),
        // 卡片/group 的「浅灰」是固定色，不能跟着 --sidebar-background/--canvas-background 漂移。
        "light-gray" => "var(--color-oink-gray-100)".to_string(),
        c if is_custom_hex(c) => c.to_ascii_lowercase(),
        token => by_card_token(token)
            .map(|s| s.canvas_css.to_string())
            .unwrap_or_else(|| "var(--surface-background)".to_string()),
    })
}

/// group 内容区那枚工具图标的小色块（SVG `fill`）：缺省 = `--sidebar-background`（不能用 [`swatch_fill`] 兜底），
/// 其余与 [`group_body_css`] 一致。
pub fn group_body_fill(color: Option<&str>) -> String {
    let owned = color.map(str::to_string);
    group_body_css(&owned).unwrap_or_else(|| "var(--color-oink-gray-100)".to_string())
}

#[cfg(test)]
mod tests;
