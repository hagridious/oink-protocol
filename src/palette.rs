//! 卡片 / 画板 / 画布背景**色板的唯一表**（12 格、6×2；取值与视觉见
//! `docs/features/39-color-palette.md` 与 `docs/contract/tokens/visual-tokens.md`）。
//!
//! 六处消费（卡片背景 class、侧栏 Color、画布菜单、表格单元格、分享预览、回收站）**都从这里取**，
//! 每处只做本处的一次性映射；**新增消费点不要另写一张色表**，否则同一块颜色会出现第二份定义。

/// 一个色板项：同一颜色在四个消费点的口径 + 是否为深色底。
///
/// 全字段都是 `&'static str` / `bool`，故 `Copy`，循环里可随意取值。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swatch {
    /// 卡片 `color` 字段的取值（白 = `"transparent"`、黑 = `"black"`）。
    pub card_token: &'static str,
    /// 画布 `canvas_bg` 的取值（白 = `"transparent"`、黑 = `"ink"`）。
    pub canvas_token: &'static str,
    /// 色块**可访问名**（`aria-label`）的字典键，**不得直接把 token 当可访问名**
    /// （`ink` / `transparent` 是开发者标识，读屏会照念；`docs/contract/ui/wording.md §9`）。黑的两个 token
    /// 共用一个可访问名（人读的是「黑色」，不是内部口径）。
    pub a11y_key: &'static str,
    /// 卡片背景 class（`oink-canvas/ui/src/cards/mod.rs` 的 `card_color_class`）。
    pub card_class: &'static str,
    /// 侧栏 Color 面板色块 class（`.menu-swatch` 的颜色部分；白块**不描边**）。
    /// 卡片 / 画板右键菜单不用它（颜色入口唯一在左侧工具栏）。
    pub menu_class: &'static str,
    /// 画布菜单色块 class（`.canvas-swatch` 的颜色部分；白块**描边**，两套设计刻意不同）。
    pub canvas_menu_class: &'static str,
    /// 画布背景 CSS 值（`Store::canvas_bg_css`）。
    pub canvas_css: &'static str,
    /// 是否深色底（黑 / zinc-500 / zinc-700）：卡片加 `card-tinted`、sidebar 走 `.sidebar--dark`。
    pub dark: bool,
    /// 第 12 格「默认 / 清除」：不是颜色，点击写 `None`；不进卡片/画布的实际 token。
    pub default: bool,
}

impl Swatch {
    /// **这一格是不是"透明"**（面板里画小棋盘格、工具按钮那枚小色块也画棋盘）。
    /// 判据只有一处（[`TRANSPARENT_TOKEN`]），别在菜单/侧栏里硬写字符串。
    pub fn is_transparent(&self) -> bool {
        self.card_token == TRANSPARENT_TOKEN
    }

    /// 这一格是不是「默认 / 清除」。
    pub fn is_default(&self) -> bool {
        self.default
    }
}

/// **只给画笔用的三格**（橙 / 紫 / 蓝绿）：draw 的 11 色里有它们，但卡面色板不提供；
/// 卡片渲染不走这张表（旧卡片存着这些 token 会按 Surface 显示）。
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
/// 色板唯一表，**顺序 = 菜单里色块的 DOM 顺序**：
/// **透明 / Surface / 黑 / 浅灰 / 灰 / zinc-500 / zinc-700 / 红 / 绿 / 蓝 / 黄 / 默认清除**
/// （12 格，行优先排进 **6 列 × 2 行**；第 12 格不是颜色）。每行都要过
/// `src/palette/tests.rs::swatch_table_is_pinned_verbatim`（逐字钉住）。
///
/// **「自定义」不在表里**：侧栏与画布都用常驻取色器，色板本身只放这 12 格。
/// 色板之外的旧 token 不再兼容：老数据里的颜色直接按 surface 渲染。
pub const SWATCHES: [Swatch; 12] = [
    // **① 透明**：真的不填色，不兼职"白"；面板画棋盘格。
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
    // **② Surface**：主题表面色（Light 白 / Dark zinc-800）。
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
    // **③ 黑**：卡片 token `black` / 画布 token `ink`，渲染都是纯黑。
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
    // **④ 浅灰**：固定 `#f3f4f6`，复用旧 token。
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
    // **⑤ 灰**：复用旧 `gray` token（#d4d4d4），旧数据仍有对应格。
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
    // **⑥ zinc-500**：中性深灰，白字。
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
    // **⑦ zinc-700**：接近黑的深灰，白字。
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
    // **⑧ 红 / ⑨ 绿 / ⑩ 蓝 / ⑪ 黄**：仅保留四个固定彩色，沿用现有粉彩 token。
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
    // **⑫ 默认 / 清除**：不是颜色，点击写 `None`；面板画斜线。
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

/// 绘画笔迹专用 11 色（白/浅灰/灰/黑 + 红橙黄绿蓝紫蓝绿）；不跟主色板缩减。
pub fn draw_swatches() -> Vec<&'static Swatch> {
    [
        "white",
        "light-gray",
        "gray",
        "black",
        "red",
        "orange",
        "yellow",
        "green",
        "blue",
        "purple",
        "teal",
    ]
    .iter()
    .filter_map(|t| {
        SWATCHES
            .iter()
            .chain(DRAW_ONLY_SWATCHES.iter())
            .find(|s| s.card_token == *t)
    })
    .collect()
}

/// `cyan` / `pink` 不在色板里（**仍能读回来**：`oink-canvas/ui/src/cards/mod.rs` 的 `card_color_class` 存量兜底里留着它们，
/// 老数据照旧渲染）。
pub const TRANSPARENT_TOKEN: &str = "transparent";

/// 按卡片 `color` token 查表（表外的存量值由调用点单独兜底）。
pub fn by_card_token(token: &str) -> Option<&'static Swatch> {
    SWATCHES.iter().find(|s| s.card_token == token)
}

// ── 自定义颜色（`#rrggbb`）────────────────────────────────────────────────────────────
//
// 自定义色**直接存 `#rrggbb`**。**token 与自定义色共用同一个字段**（`color` /
// `boards.canvas_bg`），一个事实一个家：不新增字段、不动 schema 版本，老数据与老 `.oink`
// 文件照原样能读（约束 16：契约只做加法）。
//
// 渲染侧的分工：**token → 查表得 class**（Tailwind 类名是编译期生成的）；**自定义色 → inline
// `background-color`**（任意值没法让 Tailwind 生成 class）。分派只在 [`custom_bg`] 一处，
// 调用点只多一个 `style:background-color` 绑定（`None` 时 Leptos 不写这条样式）。

/// 自定义色的**唯一写法**：`#` + 6 位十六进制。3 位简写 / 8 位带 alpha / 函数式颜色一律不接受
/// （契约越窄，导出与跨端越稳）。**大小写都认**，写入口用 [`normalize_custom_hex`] 落到小写。
pub fn is_custom_hex(v: &str) -> bool {
    let b = v.as_bytes();
    b.len() == 7 && b[0] == b'#' && b[1..].iter().all(u8::is_ascii_hexdigit)
}

/// 写入口（侧栏面板 / REST / MCP）的**规范化**：`#RRGGBB` 与 `#rrggbb` 都接受，统一返回小写那种；
/// 其它一律 `None`。**存的一律是小写**，所以渲染侧只需要 [`is_custom_hex`] 这条便宜判据。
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

/// 亮度判据接受的输入：`#rgb` / `#rrggbb` / `rgb(...)`；统一成 6 位 hex。
/// 主题允许更多 CSS 颜色，但侧栏反白只需要常见格式；解析不了按浅色处理。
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

/// **自定义色该配浅色文字吗**（深底 → `card-tinted` 白字）。阈值 **0.22** 的来历：
/// 白字要够到 4.5:1 需 L ≤ 0.183、正文色字要够到 4.5:1 需 L ≥ 0.25，取两者之间，
/// 两侧都不至于掉出 4.5:1 太远。**token 不走这里**：表里的 `dark` 列是人工挑的，更准。
pub fn prefers_light_text(hex: &str) -> bool {
    relative_luminance(hex).is_some_and(|l| l < 0.22)
}

/// **底色要不要内联覆盖**：自定义色 → `Some("#rrggbb")`；token / 存量值 / 未知值 → `None`
/// （底色由 class 给，见 `oink-canvas/ui/src/cards/mod.rs` 的 `card_color_class`）。调用点写法：
/// `style:background-color=move || palette::custom_bg(&card.color)`。
pub fn custom_bg(color: &Option<String>) -> Option<String> {
    color.as_deref().filter(|c| is_custom_hex(c)).map(str::to_string)
}

/// **`background-color` 的内联样式串**（自定义色专用）：不是自定义色时返回**空串**
/// （底色仍由 `bg-*` class 给），是自定义色时返回 `background-color:#aabbcc`。
///
/// 为什么收在这里：这段 `.map(|c| format!("background-color:{c}")).unwrap_or_default()`
/// 若在 **10 个卡面 + 画板图标 + group 两处**各抄一份（12 份），色板一改口径
/// （例如"自定义色也要走 token"）就得改 12 处、且必然漂移。**卡面只会给 `Some(自定义色)` 或 token/None**，
/// 所以这里只认自定义色，别拿它当"任意色 → CSS"用（那条是 [`swatch_fill`] / [`group_body_css`] /
/// `oink-canvas/ui/src/store/board.rs` 的 `canvas_bg_css`）。
pub fn custom_bg_style(color: &Option<String>) -> String {
    custom_bg(color).map(|c| inline_bg(&c)).unwrap_or_default()
}

/// 把**一个 CSS 颜色值**包成内联样式串（`background-color:<css>`）。
///
/// 与 [`custom_bg_style`] 的分工：那个是"从卡片色字段取自定义色"，这个是"手上已经有值了
/// （`group_body_css` 的结果，可能是 token 也可能是自定义色）"。
/// 两者都只为收掉那句四处抄的 `format!("background-color:{c}")`。
pub fn inline_bg(css: &str) -> String {
    format!("background-color:{css}")
}

/// 按画布 `canvas_bg` token 查表（表外的存量值由调用点单独兜底）。
pub fn by_canvas_token(token: &str) -> Option<&'static Swatch> {
    SWATCHES.iter().find(|s| s.canvas_token == token)
}

/// **颜色目标的口径**（不含 id 的那一半）：决定"没设过颜色时默认亮哪一枚"与"「白」块按下写什么"。
///
/// **唯一出处**，侧栏面板与工具栏按钮那枚色块都从这里取（同一件事不写第二份实现；
/// 颜色入口唯一在左侧工具栏，右键菜单没有颜色入口）。带 id 的那一半在 `oink-canvas/ui/src/store/color.rs` 的 `ColorTarget`，它委托到这里。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorKind {
    /// 画板封面底色（`boards.color`）
    Board,
    /// **卡片内容区的底色**：group 成员区（`cards.color`，
    /// `None` = 不动，用各自的缺省浅灰）。
    GroupBody,
    /// 普通卡片的背景色（`cards.color`，`None` 就是白卡）
    Card,
    /// **默认透明底的卡片**（draw 的 SVG 笔迹卡、image 卡）：`None` 不是白，而是真的不填色；
    /// 色板因此默认圈「透明」，选「白」要写显式 `"white"`。
    TransparentCard,
}

impl ColorKind {
    /// 没设过颜色时的**实际缺省色**（供取色器初始值/工具栏底色；色板选中态是「默认/清除」格）。
    ///
    /// - 画板封面缺省 = `--board-cover-background-default`（Light `#d1d5dc` / Dark `#52525b`），
    ///   不在 12 色板里；“默认/清除”格负责选中态；
    /// - group 内容区缺省 = **浅灰**（`.group-body` 自己的 `--sidebar-background`：
    ///   它**就是**色板里的「浅灰」，所以这格可以正当地圈起来）；
    /// - 普通卡片缺省 = **白**（`None` 就是白卡，所以圈「白」那一格）；
    /// - draw / image 卡缺省 = **透明**（`None` 就是 SVG/图片直接落在画布上，圈「透明」那一格）。
    pub fn default_token(self) -> &'static str {
        match self {
            ColorKind::Board => "",
            ColorKind::GroupBody => "light-gray",
            ColorKind::Card => "white",
            ColorKind::TransparentCard => TRANSPARENT_TOKEN,
        }
    }

    /// **「白」那一格按下写什么**：`Some(token)` = 写这个 token（画板封面 / group 内容区 / 透明卡），
    /// `None` = **清空**（普通卡片的 `None` 本来就是白卡，不写多余的 token）。
    ///
    /// 白是**真白**（`"white"` → `--surface-background`），不是"写 `transparent` 假装白"；
    /// 透明另有它自己那一格（[`Swatch::is_transparent`]，真的不填色）。
    pub fn white_token(self) -> Option<&'static str> {
        match self {
            ColorKind::Board | ColorKind::GroupBody | ColorKind::TransparentCard => Some("white"),
            ColorKind::Card => None,
        }
    }
}

/// 卡片 `color` 是否为深色底：token 取表里的 `dark` 列（人工挑的），**自定义色按亮度判**
/// （`prefers_light_text`），深色卡正文切白（`card-tinted`）。
pub fn is_dark_card(color: &Option<String>) -> bool {
    let Some(c) = color.as_deref() else {
        return false;
    };
    match by_card_token(c) {
        Some(sw) => sw.dark,
        None => prefers_light_text(c),
    }
}

/// 卡片 `color` 是否为**浅色底**：色板里除白/黑/透明之外的格子（浅灰、12 色 200 档）与浅色自定义色。
///
/// 浅底卡在 **Dark 主题**下要转深字（`.card-tinted-light` 把 `--text-*` 角色绑到 `-on-light` 那套）；
/// `white` 走 `--surface-background`（随主题一白一深），`transparent` 跟随卡种默认底色，
/// 两者都由主题决定，不在这里判。
pub fn is_light_card(color: &Option<String>) -> bool {
    let Some(c) = color.as_deref() else {
        return false;
    };
    match by_card_token(c) {
        Some(sw) => !sw.dark && sw.card_token != "white" && sw.card_token != TRANSPARENT_TOKEN,
        None => !prefers_light_text(c),
    }
}

/// **画布底色是否为深色**（与 [`is_dark_card`] 同一件事、**另一列**）：token 走**画布列**
/// （`by_canvas_token`，黑在画布列叫 `"ink"`，在卡片列才叫 `"black"`），自定义色按亮度。
///
/// 用途：侧栏背景跟随画布底色（两者必须同步），深色底要整体反白（`.sidebar--dark`）；
/// 若这里只认 `Some("ink")` 这一枚 token，**自定义深色（如 `#3b2a6b`）就不反白**。
pub fn is_dark_canvas(bg: &Option<String>) -> bool {
    let Some(c) = bg.as_deref() else {
        return false;
    };
    match by_canvas_token(c) {
        Some(sw) => sw.dark,
        None => prefers_light_text(c),
    }
}

/// 方格纸细线/粗线的“与画布底色混合”比例（6% 黑/白）。
pub const GRAPH_LINE_MIX_PERCENT: u8 = 6;
/// header / sidebar / 右键菜单分割线的同族混合比例（定为 15%）。
pub const SIDEBAR_DIVIDER_MIX_PERCENT: u8 = 15;

/// **分割线的固定混色规则**：底色 85% + 15% 黑/白。
/// 不复用 `canvas_line_mix` 的纯黑特判：分割线要严格按自己的背景色算。
pub fn divider_line_mix(base_css: &str, dark: bool) -> String {
    format!(
        "color-mix(in oklab, {base_css} {}%, {})",
        100 - SIDEBAR_DIVIDER_MIX_PERCENT,
        if dark { "white" } else { "black" }
    )
}

/// 已知具体背景色时的分割线色：先按亮度判断方向，再走 [`divider_line_mix`]。
/// 用于主题里取得到实际值的菜单 / 面板底；header、sidebar 这类背景是 CSS var 或运行时画布色的，
/// 仍由调用方传 `dark`，避免重复解析。
pub fn divider_line_mix_for_background(base_css: &str) -> String {
    divider_line_mix(base_css, prefers_light_text(base_css))
}

/// sidebar 分割线：使用 sidebar 自己的底色走 [`divider_line_mix`]。
pub fn sidebar_line_mix(sidebar_css: &str, dark: bool) -> String {
    divider_line_mix(sidebar_css, dark)
}

/// **画布底色的混合线颜色**（graph paper 使用；sidebar 分割线走 [`sidebar_line_mix`]）：
/// 画布 CSS 底色 `100 - other_percent`% + 黑/白 `other_percent`%。
///
/// 透明底用 `--canvas-background` 当基色；纯黑用 `--fill-color-dark` 当基色（与画布参考线同一特判，
/// 否则纯黑混白仍是近黑、线看不见）。返回可直接写进 `color-mix(...)` 的字符串。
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

/// **写入口的合法性判据**（三个写入口共用这一条，别各写一份）：
/// REST `/ops` patch 的卡片 `color`、画板路由的 `color` / `canvasBg`、MCP 的 `style_color`。
///
/// 合法 = 色板里的 token（卡片列或画布列都算：黑在两边分别是 `black` / `ink`）**或**自定义 `#rrggbb`。
/// **不在色板里的值（`"cyan"` / `"pink"` 与画笔的鲜艳色名）不在其列**：它们只是"读得回来"的老数据
/// （渲染见 `oink-canvas/ui/src/cards/mod.rs` 的 `card_color_class` 存量兜底），新写入一律走色板或自定义色
/// （与 MCP 那条 `checked_color` 的口径一致）。`"white"` **是**色板 token。
///
/// **导入 `.oink` / 单卡交换不走这里**：那是"恢复既有数据"，遇到没见过的值按默认色渲染即可，
/// 不该让整次导入失败。
pub fn is_writable_color(v: &str) -> bool {
    SWATCHES
        .iter()
        .any(|s| !s.is_default() && (s.card_token == v || s.canvas_token == v))
        || is_custom_hex(v)
}

/// **侧栏 Color 按钮里那枚「当前颜色」小色块的填充值**（SVG `fill`：按钮里的颜色跟着设置走）。
///
/// 口径与**弹出面板里被圈住的那一枚**一致：`None`（没设过）→ `default_token` 那枚
/// （普通卡 = `"white"`；group 内容区 = `"light-gray"`；画板缺省不在色板里，见
/// [`board_cover_fill`]）。取值复用表里的 `canvas_css` 列（`var(--color-*)` 这种 CSS 值，
/// **只走 token，不写字面色值**）；
/// **唯一例外 = 「白」**：卡片/画板口径下它是 `transparent`，但按钮的底是灰板，透明会被看成
/// "没有色块"，故按色板白块的口径画**一块白**（`--surface-background`）。
///
/// 表外的存量值与未知值一律按这块白的口径兜底。
/// **返回 `String` 而不是 `&'static str`**：自定义色是运行时的 `#rrggbb`，
/// 借不出来（token 那几档仍是 `var(--color-*)`，**不写字面色值**，约束 8）。
pub fn swatch_fill(color: Option<&str>, default_token: &str) -> String {
    const WHITE: &str = "var(--surface-background)";
    match color.unwrap_or(default_token) {
        // 透明 = **真的没有填充**（与"白"是两格）。当 SVG `fill` 用时它画不出东西，
        // 所以**凡是会显示给用户的地方都要同时看 `is_transparent` 走棋盘格**（`IconColor` 的
        // `checker`、色板那一格的 `.swatch-checker`），只靠这个字符串会看成"没有色块"。
        "transparent" => "transparent".to_string(),
        c if is_custom_hex(c) => c.to_ascii_lowercase(),
        token => by_card_token(token).map(|s| s.canvas_css).unwrap_or(WHITE).to_string(),
    }
}

/// **画板封面 Color 工具那枚小色块的填充值**。
///
/// 画板缺省不是色板里的 deep gray，而是 `--board-cover-background-default`
/// （Light `#d1d5dc` / Dark `#52525b`）；显式颜色仍走 [`swatch_fill`] 的色板口径。
/// 面板取色器/卡面 glyph 必须用同一份实际底色，否则会出现"看着不同、色号相同"。
pub fn board_cover_fill(color: Option<&str>) -> String {
    match color {
        None => "var(--board-cover-background-default)".to_string(),
        Some(c) => swatch_fill(Some(c), "gray"),
    }
}

/// **group 内容区底色的 CSS 值**（`oink-canvas/ui/src/groups.rs`（GroupView）用它写 inline `background-color`；
/// `None` = **不动**，即 `.group-body` 自己的 `--sidebar-background` 缺省；「白」= `var(--surface-background)`
/// = **白底**（body 是 `.group-card` 的子里，白就是干净的白，不是"透出画布"）。
///
/// **为什么走 inline style 而不是给一个 `bg-*` class**：`.group-body` 自己的
/// `bg-sidebar-background` 写在语义类里，色板那几个 `bg-red` 之类的 utility **压不过它**，
/// inline 的 `background-color` 才稳。取值仍是**主题 token**（`var(--color-*)`，约束 8），只有自定义色是字面值。
///
/// 与 [`swatch_fill`] 同一套取值口径 → **工具按钮那枚小色块与内容区看到的颜色必然一致**。
pub fn group_body_css(color: &Option<String>) -> Option<String> {
    let c = color.as_deref()?;
    Some(match c {
        // 「透明」= 真的不填色（露出 `.group-card` 的白底 → 视觉上也是白，但语义与「白」那格不同：
        // 白是"明确刷成 `--surface-background`"，透明是"这一层不刷"）。两格是分开的两个色板项。
        "transparent" => "transparent".to_string(),
        // 卡片/group 的「浅灰」是固定色，不能跟着 --sidebar-background/--canvas-background 漂移。
        "light-gray" => "var(--color-oink-gray-100)".to_string(),
        c if is_custom_hex(c) => c.to_ascii_lowercase(),
        token => by_card_token(token)
            .map(|s| s.canvas_css.to_string())
            .unwrap_or_else(|| "var(--surface-background)".to_string()),
    })
}

/// **group 内容区那枚工具图标里的小色块**（侧栏 Color 按钮的 SVG `fill`）：
/// 缺省（`None`）= **内容区实际的缺省底色** `--sidebar-background`（不能用 [`swatch_fill`] 的空串兜底，
/// 那会画成一块白，内容区缺省不是白）；其余与内容区渲染值完全一致（[`group_body_css`]）。
pub fn group_body_fill(color: Option<&str>) -> String {
    let owned = color.map(str::to_string);
    group_body_css(&owned).unwrap_or_else(|| "var(--color-oink-gray-100)".to_string())
}

#[cfg(test)]
mod tests;
