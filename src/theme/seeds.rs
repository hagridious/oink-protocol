//! 主题契约的种子表：内置主题的默认值、内部 token 与根。
//!
//! 这里只放**数据**；解析、派生与校验在 `src/theme.rs`。表名与顺序是生成物
//! （`docs/generated/theme-variables.md`）与闸门的输入，移动时同步 `scripts/check_theme_*`。

/// **语义根**：4 个语义色的"品牌值"。所有用量（文字/底纹/按钮/编辑器）都从它们派生。
/// 它们本身属于主题契约（可钉住），Light / Dark 各有一套默认。
pub const SEMANTIC_ROOTS: &[(&str, &str)] = &[
    ("--color-danger", "#e7000b"),
    ("--color-success", "#008236"),
    ("--color-warning", "#ca3500"),
    ("--color-info", "#007a55"),
];

pub(super) const SEMANTIC_ROOTS_DARK: &[(&str, &str)] = &[
    ("--color-danger", "#ff6467"),
    ("--color-success", "#05df72"),
    ("--color-warning", "#ffd230"),
    ("--color-info", "#46ecd5"),
];

/// **标量根**：不是颜色、也不是几何的主题参数（目前只有阴影强度）。
pub const SCALAR_ROOTS: &[(&str, &str)] = &[("--shadow-strength", "1")];

pub(super) const SCALAR_ROOTS_DARK: &[(&str, &str)] = &[("--shadow-strength", "2.2")];

/// **One Dark**：内置主题的种子（只写根，其余派生）。
pub(super) const ONE_DARK_SEED: &[(&str, &str)] = &[
    ("--canvas-background", "#282c34"),
    ("--surface-background", "#2c313a"),
    ("--text-body", "#abb2bf"),
    ("--text-link", "#61afef"),
    ("--color-danger", "#e06c75"),
    ("--color-success", "#98c379"),
    ("--color-warning", "#e5c07b"),
    ("--color-info", "#56b6c2"),
    ("--sidebar-background", "#21252b"),
    ("--border-color-default", "#181a1f"),
];

/// **One Light**：内置浅色主题的种子。
pub(super) const ONE_LIGHT_SEED: &[(&str, &str)] = &[
    ("--canvas-background", "#fafafa"),
    ("--surface-background", "#ffffff"),
    ("--text-body", "#383a42"),
    ("--text-link", "#4078f2"),
    ("--color-danger", "#e45649"),
    ("--color-success", "#50a14f"),
    ("--color-warning", "#986801"),
    ("--color-info", "#0184bc"),
    ("--sidebar-background", "#f0f0f0"),
    ("--border-color-default", "#d3d3d3"),
];

/// **必选变量**：缺失时由这里的内置默认值补齐，服务端始终把它们放进有效变量。
///
/// **Light = Tailwind `gray`**：canvas/header `gray-50`、sidebar `gray-100`、卡片 white、
/// 正文 `gray-800`、次要 `gray-500`、弱 `gray-400`、边框 `gray-200`、线 `gray-300`。
/// 值必须与当前实现一致：改了这里等于改 Oink 的默认外观，不能顺手改。
/// 声明顺序 = 生成的 `docs/generated/theme-variables.md` 的分组顺序：canvas → header → sidebar → menu →
/// spotlight → search → agent → trash → palette → board → group → 卡种 → table；
/// 运行时主题 JSON 按 `theme_sort_key` 排序写出，不取这里的声明顺序。
pub const DEFAULT_VARIABLES: &[(&str, &str)] = &[
    // group: canvas
    ("--canvas-background", "#f9fafb"),
    // group: header
    ("--header-background", "#f9fafb"),
    ("--header-text-color", "var(--text-body)"),
    ("--header-text-size", "12px"),
    ("--header-icon-color", "#6a7282"),
    ("--header-icon-background", "transparent"),
    ("--header-icon-hover-color", "#1e2939"),
    ("--header-icon-hover-background", "#f3f4f6"),
    (
        "--dock-ghost-shadow",
        "0 6px 16px color-mix(in oklab, #1e2939 18%, transparent)",
    ),
    // group: sidebar
    ("--sidebar-background", "#f3f4f6"),
    ("--sidebar-text-color", "var(--text-body)"),
    ("--sidebar-text-size", "10px"),
    ("--sidebar-icon-background", "#ffffff"),
    (
        "--profile-shadow",
        "0 11px 15px -7px rgba(30, 41, 57, 0.2), 0 9px 46px 8px rgba(30, 41, 57, 0.12), 0 24px 38px 3px rgba(30, 41, 57, 0.14)",
    ),
    ("--sidebar-icon-shadow", "0 1px 1px rgba(30, 41, 57, 0.2)"),
    // group: popover
    ("--popover-background", "#ffffff"),
    ("--popover-item-text-color", "var(--text-body)"),
    ("--popover-item-text-size", "12px"),
    ("--popover-item-hover-background", "#f3f4f6"),
    ("--popover-shadow", "0 1px 3px rgba(30, 41, 57, 0.2)"),
    ("--popover-radius", "8px"),
    // group: menu
    ("--menu-background", "#ffffff"),
    ("--menu-text-color", "var(--text-body)"),
    ("--menu-keycap-background", "#d1d5dc"),
    ("--menu-keycap-text-color", "#101828"),
    ("--menu-item-hover-background", "#f3f4f6"),
    ("--menu-radius", "8px"),
    ("--menu-border-width", "0px"),
    ("--menu-border-color", "transparent"),
    (
        "--menu-shadow",
        "0 11px 15px -7px rgba(30, 41, 57, 0.2), 0 9px 46px 8px rgba(30, 41, 57, 0.12), 0 24px 38px 3px rgba(30, 41, 57, 0.14)",
    ),
    // group: spotlight
    // 兼容保留：当前板使用下一行的 hover 底色，这个键不再参与。
    ("--spotlight-current-background", "#e5e7eb"),
    ("--spotlight-item-hover-background", "#f3f4f6"),
    ("--spotlight-input-border-color", "#1e2939"),
    ("--spotlight-input-border-width", "0.5px"),
    ("--spotlight-input-focus-border-color", "#1e2939"),
    ("--spotlight-input-focus-border-width", "0.5px"),
    (
        "--spotlight-shadow",
        "0 11px 15px -7px rgba(30, 41, 57, 0.2), 0 9px 46px 8px rgba(30, 41, 57, 0.12), 0 24px 38px 3px rgba(30, 41, 57, 0.14)",
    ),
    // group: search
    ("--search-hit-color", "#fee685"),
    ("--search-input-border-color", "#1e2939"),
    ("--search-input-border-width", "0.5px"),
    ("--search-input-focus-border-color", "#1e2939"),
    ("--search-input-focus-border-width", "0.5px"),
    (
        "--search-shadow",
        "0 11px 15px -7px rgba(30, 41, 57, 0.2), 0 9px 46px 8px rgba(30, 41, 57, 0.12), 0 24px 38px 3px rgba(30, 41, 57, 0.14)",
    ),
    // group: agent
    ("--agent-inspector-background", "#f3f4f6"),
    ("--agent-inspector-border-color", "#d1d5dc"),
    ("--agent-card-border-color", "#d1d5dc"),
    ("--agent-approval-head-background", "#e5e7eb"),
    ("--agent-inspector-text-color", "var(--text-body)"),
    ("--agent-chat-user-background", "#bedbff"),
    ("--agent-chat-user-text-color", "var(--text-body)"),
    ("--agent-flash-color", "#fee685"),
    ("--agent-chat-shadow", "0 1px 2px 0 rgba(30, 41, 57, 0.2)"),
    ("--agent-send-background", "#1e2939"),
    ("--agent-send-text-color", "#f4f4f5"),
    ("--agent-plus-background", "#e5e7eb"),
    ("--agent-plus-hover-background", "#d1d5dc"),
    // group: agent fab（画布右下角的浮动入口）
    ("--agent-fab-background", "#ffffff"),
    ("--agent-fab-icon-color", "#1e2939"),
    ("--agent-fab-border-color", "#e5e7eb"),
    ("--agent-fab-hover-background", "#f3f4f6"),
    (
        "--agent-fab-shadow",
        "0 11px 15px -7px rgba(30, 41, 57, 0.2), 0 9px 46px 8px rgba(30, 41, 57, 0.12), 0 24px 38px 3px rgba(30, 41, 57, 0.14)",
    ),
    // group: palette
    ("--palette-ring-color", "#1e2939"),
    ("--palette-ring-width", "1px"),
    // group: preferences（面板阴影 = profile-shadow 的同值快照；图标按钮用独立底色）
    ("--preferences-icon-background", "#f3f4f6"),
    ("--preferences-icon-hover-background", "#e5e7eb"),
    ("--preferences-icon-color", "#1e2939"),
    ("--preferences-icon-radius", "8px"),
    (
        "--preferences-shadow",
        "0 11px 15px -7px rgba(30, 41, 57, 0.2), 0 9px 46px 8px rgba(30, 41, 57, 0.12), 0 24px 38px 3px rgba(30, 41, 57, 0.14)",
    ),
    // group: board
    ("--board-cover-background-default", "#d1d5dc"),
    ("--board-cover-text-color", "var(--text-title-on-light)"),
    ("--board-cover-text-color-on-dark", "var(--text-body-on-dark)"),
    ("--board-name-text-color", "var(--text-body)"),
    ("--board-name-text-color-on-dark", "var(--text-body-on-dark)"),
    ("--board-border-color", "#d1d5dc"),
    ("--board-border-width", "0.5px"),
    ("--board-shadow", "none"),
    // group: group
    ("--group-border-color", "#d1d5dc"),
    ("--group-border-width", "0.5px"),
    ("--group-radius", "0px"),
    ("--group-shadow", "none"),
    ("--group-title-background-default", "#ffffff"),
    ("--group-body-background-default", "#f3f4f6"),
    ("--group-drop-ring-color", "#1e2939"),
    ("--group-drop-ring-width", "2px"),
    // group: card
    // 6 种内置卡（note / link / file / image / draw / table）共用一套几何与表面；扩展卡沿用
    // 同一套；image / draw 的底色例外（透明）。新增卡种不需要再复制 5 个键。
    ("--card-border-color", "#d1d5dc"),
    ("--card-border-width", "0.5px"),
    ("--card-radius", "0px"),
    ("--card-shadow", "none"),
    ("--card-background-default", "#ffffff"),
    ("--image-background-default", "transparent"),
    ("--draw-background-default", "transparent"),
    // group: annotation
    ("--annotation-badge-background", "#2b7fff"),
    ("--annotation-badge-text", "#ffffff"),
    ("--annotation-badge-ring", "var(--surface-background)"),
    // group: inspector
    // 右侧共享 Inspector；Agent 仍用 --agent-inspector-background。
    ("--inspector-background", "#f3f4f6"),
    // 发现 / 回收站 / 扩展 Inspector / Agent / 联系人 五个右侧面板共用；默认值 = 回收站当前阴影。
    ("--inspector-shadow", "-8px 0 30px rgba(30, 41, 57, 0.12)"),
    // group: settings
    // Settings 内的选中环（语言按钮 / 主题卡 / 字体预览卡 / Agent 模型选项）；宽度默认 1px。
    ("--settings-ring-selected-color", "#1e2939"),
    ("--settings-ring-width", "1px"),
    // group: tag
    // 发现筛选 chip 共用。
    ("--tag-background", "#f3f4f6"),
    ("--tag-border-color", "#d1d5dc"),
    ("--tag-border-width", "1px"),
    // group: table
    // **所有表格线同宽**（外框 / 单元格 / 标签分割线都读 --table-border-width）；
    // 外框色默认与网格色同档，整张表看起来就是一张连续网格。
    ("--table-border-color", "#99a1af"),
    ("--table-border-width", "0.5px"),
    ("--table-title-background-default", "#ffffff"),
    ("--table-body-background-default", "#ffffff"),
    ("--table-header-background-default", "#d1d5dc"),
    ("--table-grid-color", "#99a1af"),
    ("--table-ring-color", "#1e2939"),
    ("--table-ring-width", "2px"),
    ("--table-label-background", "#ffffff"),
    ("--table-label-font-color", "var(--text-caption)"),
    ("--table-label-selected-background", "#d1d5dc"),
    ("--table-label-selected-font-color", "var(--text-body)"),
    // group: editor
    // 选中文字色 / 背景色（Tiptap Color + Highlight）。五个语义色，Light/Dark 各一套；
    // 值只用于调色板，编辑器把变量名写进 mark，因此主题切换时自动跟随。
    ("--text-color-accent", "#1c398e"),
    ("--text-color-success", "#008236"),
    ("--text-color-warning", "#ca3500"),
    ("--text-color-danger", "#e7000b"),
    ("--text-color-info", "#007a55"),
    ("--highlight-accent", "#dbeafe"),
    ("--highlight-success", "#dcfce7"),
    ("--highlight-warning", "#fee685"),
    ("--highlight-danger", "#ffc9c9"),
    ("--highlight-info", "#a2f4fd"),
    // group: bubble
    // note 的选中文字工具浮层：surface / 按钮几何 / 按钮颜色。
    ("--bubble-background", "#ffffff"),
    ("--bubble-color-background", "#ffffff"),
    ("--bubble-shadow", "0 1px 3px rgba(30, 41, 57, 0.2)"),
    ("--bubble-radius", "8px"),
    ("--bubble-padding", "4px"),
    ("--bubble-gap", "2px"),
    ("--bubble-button-size", "28px"),
    ("--bubble-button-radius", "5px"),
    ("--bubble-button-color", "#1e2939"),
    ("--bubble-button-hover-background", "#f3f4f6"),
    ("--bubble-swatch-ring-color", "#d1d5dc"),
    ("--bubble-swatch-ring-active-color", "#1c398e"),
    ("--bubble-swatch-ring-width", "2px"),
];

/// **内置 Dark 的覆盖值**；没列出的键沿用 Light 默认值（尺寸 / 圆角不变）。
/// 只覆盖表面：底色、文字、图标、边框、阴影。值属于内置主题，不是用户契约。
pub const DARK_VARIABLE_OVERRIDES: &[(&str, &str)] = &[
    // 表面：canvas = zinc-950，chrome = zinc-900，卡片/菜单 = zinc-800。
    ("--canvas-background", "#18181b"),
    ("--header-background", "#18181b"),
    ("--header-icon-color", "#a1a1aa"),
    ("--header-icon-hover-color", "#f4f4f5"),
    ("--header-icon-hover-background", "#27272a"),
    (
        "--dock-ghost-shadow",
        "0 6px 16px color-mix(in oklab, #000000 18%, transparent)",
    ),
    ("--sidebar-background", "#18181b"),
    ("--sidebar-icon-background", "#27272a"),
    // popover
    ("--popover-background", "#27272a"),
    ("--popover-item-hover-background", "#3f3f46"),
    ("--popover-shadow", "0 1px 3px rgba(0, 0, 0, 0.5)"),
    // menu
    ("--menu-background", "#27272a"),
    // 键帽要比条目 hover 底色亮一档，否则 hover 时键帽与行底同色、看起来"没有背景"。
    ("--menu-keycap-background", "#52525b"),
    ("--menu-keycap-text-color", "#d4d4d8"),
    ("--menu-item-hover-background", "#3f3f46"),
    (
        "--menu-shadow",
        "0 11px 15px -7px rgba(0, 0, 0, 0.5), 0 9px 46px 8px rgba(0, 0, 0, 0.3), 0 24px 38px 3px rgba(0, 0, 0, 0.3)",
    ),
    // 批注角标：同一套品牌蓝/白字，环跟随主题表面。
    ("--annotation-badge-background", "#2b7fff"),
    ("--annotation-badge-text", "#ffffff"),
    ("--annotation-badge-ring", "var(--surface-background)"),
    // 卡片：表面 zinc-800，group 内容区 zinc-900，边框 zinc-700。
    ("--card-border-color", "#3f3f46"),
    ("--card-background-default", "#27272a"),
    ("--group-border-color", "#3f3f46"),
    ("--group-title-background-default", "#27272a"),
    ("--group-body-background-default", "#18181b"),
    ("--group-drop-ring-color", "#f4f4f5"),
    ("--inspector-background", "#18181b"),
    ("--inspector-shadow", "-8px 0 30px rgba(0, 0, 0, 0.4)"),
    ("--settings-ring-selected-color", "#a1a1aa"),
    ("--tag-background", "#27272a"),
    ("--tag-border-color", "#52525b"),
    ("--table-border-color", "#52525b"),
    ("--table-title-background-default", "#27272a"),
    ("--table-body-background-default", "#27272a"),
    ("--table-header-background-default", "#3f3f46"),
    ("--table-grid-color", "#52525b"),
    // bubble: Dark 浮层比 popover 表面浅一档（zinc-700），按钮 hover 再亮一档。
    ("--bubble-background", "#3f3f46"),
    ("--bubble-color-background", "#3f3f46"),
    ("--bubble-shadow", "0 1px 3px rgba(0, 0, 0, 0.5)"),
    ("--bubble-button-color", "#f4f4f5"),
    ("--bubble-button-hover-background", "#52525b"),
    ("--bubble-swatch-ring-color", "#52525b"),
    ("--bubble-swatch-ring-active-color", "#51a2ff"),
    // editor marks: 深色下文字提亮，背景压深；仍保持正文可读。
    ("--text-color-accent", "#51a2ff"),
    ("--text-color-success", "#05df72"),
    ("--text-color-warning", "#ffd230"),
    ("--text-color-danger", "#ff6467"),
    ("--text-color-info", "#46ecd5"),
    ("--highlight-accent", "#1c398e"),
    ("--highlight-success", "#008236"),
    ("--highlight-warning", "#ca3500"),
    ("--highlight-danger", "#e7000b"),
    ("--highlight-info", "#009689"),
    ("--board-cover-background-default", "#52525b"),
    ("--board-border-color", "#3f3f46"),
    ("--agent-inspector-background", "#18181b"),
    ("--agent-inspector-border-color", "#52525b"),
    ("--agent-card-border-color", "#52525b"),
    ("--agent-approval-head-background", "#3f3f46"),
    ("--agent-chat-user-background", "#1c398e"),
    // 兼容保留：当前板使用下一行的 hover 底色，这个键不再参与。
    ("--spotlight-current-background", "#3f3f46"),
    ("--spotlight-item-hover-background", "#18181b"),
    ("--search-hit-color", "#fdc700"),
    ("--agent-flash-color", "#fdc700"),
    ("--agent-chat-shadow", "0 1px 2px 0 rgba(0, 0, 0, 0.5)"),
    ("--agent-send-background", "#f4f4f5"),
    ("--agent-send-text-color", "#1e2939"),
    ("--agent-plus-background", "#3f3f46"),
    ("--agent-plus-hover-background", "#52525b"),
    ("--agent-fab-background", "#27272a"),
    ("--agent-fab-icon-color", "#f4f4f5"),
    ("--agent-fab-border-color", "#3f3f46"),
    ("--agent-fab-hover-background", "#18181b"),
    (
        "--agent-fab-shadow",
        "0 11px 15px -7px rgba(0, 0, 0, 0.5), 0 9px 46px 8px rgba(0, 0, 0, 0.3), 0 24px 38px 3px rgba(0, 0, 0, 0.3)",
    ),
    (
        "--profile-shadow",
        "0 11px 15px -7px rgba(0, 0, 0, 0.5), 0 9px 46px 8px rgba(0, 0, 0, 0.3), 0 24px 38px 3px rgba(0, 0, 0, 0.3)",
    ),
    (
        "--preferences-shadow",
        "0 11px 15px -7px rgba(0, 0, 0, 0.5), 0 9px 46px 8px rgba(0, 0, 0, 0.3), 0 24px 38px 3px rgba(0, 0, 0, 0.3)",
    ),
    ("--preferences-icon-background", "#3f3f46"),
    ("--preferences-icon-hover-background", "#52525b"),
    ("--preferences-icon-color", "#f4f4f5"),
    ("--sidebar-icon-shadow", "0 1px 1px rgba(0, 0, 0, 0.5)"),
    (
        "--spotlight-shadow",
        "0 11px 15px -7px rgba(0, 0, 0, 0.5), 0 9px 46px 8px rgba(0, 0, 0, 0.3), 0 24px 38px 3px rgba(0, 0, 0, 0.3)",
    ),
    (
        "--search-shadow",
        "0 11px 15px -7px rgba(0, 0, 0, 0.5), 0 9px 46px 8px rgba(0, 0, 0, 0.3), 0 24px 38px 3px rgba(0, 0, 0, 0.3)",
    ),
    ("--table-label-background", "#27272a"),
    // 选中行列头的底色两套主题同值（浅灰 `#d1d5dc`），所以选中态文字必须转深：Dark 的 `--text-body`
    // 是近白（`#f4f4f5`），压在浅灰块上几乎看不清，Light 的 `--text-body` 才是深字。
    ("--table-label-selected-font-color", "var(--text-title-on-light)"),
    ("--palette-ring-color", "#f4f4f5"),
    // 与卡片选中环同一个颜色（`--system-ring-selected-color`），Light 本来就一致。
    ("--table-ring-color", "#a1a1aa"),
    // 输入框边框：白（zinc-100）在 Dark 下太亮，统一降到 zinc-400（与表格/卡片选中环同档）。
    ("--search-input-border-color", "#a1a1aa"),
    ("--search-input-focus-border-color", "#a1a1aa"),
    ("--spotlight-input-border-color", "#a1a1aa"),
    ("--spotlight-input-focus-border-color", "#a1a1aa"),
];

/// 主题契约里的内部 token（文字 / 填充 / 按钮 / tooltip / 图标 / 边框 / 环）。
/// 文档允许提到它们；守卫用它区分“内部 token”和“过期变量名”。
pub const INTERNAL_TOKENS: &[&str] = &[
    // system
    "--system-ring-selected-color",
    "--system-ring-selected-width",
    "--system-ring-icon-focus-color",
    "--system-ring-icon-focus-width",
    "--system-input-border-color",
    "--system-input-border-width",
    "--system-input-focus-border-color",
    "--system-input-focus-border-width",
    "--system-drop-ghost-shadow",
    "--system-radius-default",
    // surface
    "--surface-background",
    "--surface-border-color",
    "--color-mask",
    // shadow
    "--modal-shadow",
    // tooltip
    "--tooltip-background",
    "--tooltip-text-color",
    "--tooltip-keycap-background",
    "--tooltip-keycap-text-color",
    // text
    "--text-title",
    "--text-body",
    "--text-description",
    "--text-caption",
    "--text-placeholder",
    "--text-disabled",
    "--text-keycap",
    "--text-link",
    "--text-danger",
    "--text-success",
    "--text-title-on-light",
    "--text-title-on-dark",
    "--text-body-on-light",
    "--text-body-on-dark",
    "--text-caption-on-light",
    "--text-caption-on-dark",
    "--text-placeholder-on-light",
    "--text-placeholder-on-dark",
    "--text-link-on-light",
    "--text-link-on-dark",
    "--text-description-on-light",
    "--text-description-on-dark",
    "--text-keycap-on-light",
    "--text-keycap-on-dark",
    "--text-disabled-on-light",
    "--text-disabled-on-dark",
    "--text-on-strong",
    // icon
    "--icon-color-primary",
    "--icon-color-secondary",
    "--icon-color-faint",
    // fill（极性对 + 主题绑定）
    "--fill-color-strong",
    "--fill-color-strong-on-light",
    "--fill-color-strong-on-dark",
    "--fill-color-subtle",
    "--fill-color-subtle-on-light",
    "--fill-color-subtle-on-dark",
    "--fill-color-soft",
    "--fill-color-soft-on-light",
    "--fill-color-soft-on-dark",
    "--fill-color-medium",
    "--fill-color-medium-on-light",
    "--fill-color-medium-on-dark",
    "--fill-color-dark",
    // border
    "--border-color-default",
    "--border-color-medium",
    "--border-color-secondary",
    "--border-color-strong",
    // button
    "--button-primary-background",
    "--button-primary-border-color",
    "--button-primary-text-color",
    "--button-secondary-background",
    "--button-secondary-border-color",
    "--button-secondary-text-color",
    "--button-danger-background",
    "--button-danger-border-color",
    "--button-danger-text-color",
    // graphic
    "--graphic-line-color",
    // card
];

/// **内置 Light 的 tokens**：值 = `oink-canvas/ui/style/tailwind.css` 的 `:root` / `@theme` 默认值
/// 键集必须与 [`DARK_TOKENS`] 完全一致（守卫 `check-theme-vars` 会核对），
/// 这样 `oink-light.json` / `oink-dark.json` 结构相同、方便对照测试。
pub(super) const LIGHT_TOKENS: &[(&str, &str)] = &[
    ("--surface-background", "#ffffff"),
    ("--text-title", "#101828"),
    ("--text-body", "#1e2939"),
    ("--text-description", "#4a5565"),
    ("--text-caption", "#6a7282"),
    ("--text-placeholder", "#99a1af"),
    ("--text-disabled", "#99a1af"),
    ("--text-keycap", "#101828"),
    ("--text-link", "#ff6900"),
    ("--text-danger", "#e7000b"),
    ("--text-success", "#008236"),
    // **卡面 ink 的两套调色板**（`-on-light` / `-on-dark`）：卡片 `color` 决定的卡面极性从这里取字色，
    // 与主题无关，所以 Light / Dark 两份种子的这十个键**同值**。主题可以覆盖它们来定制卡面字色。
    ("--text-title-on-light", "#101828"),
    ("--text-title-on-dark", "#fafafa"),
    ("--text-body-on-light", "#1e2939"),
    ("--text-body-on-dark", "#f4f4f5"),
    ("--text-caption-on-light", "#6a7282"),
    ("--text-caption-on-dark", "#a1a1aa"),
    ("--text-placeholder-on-light", "#99a1af"),
    ("--text-placeholder-on-dark", "#71717a"),
    ("--text-link-on-light", "#ff6900"),
    ("--text-link-on-dark", "#ff8904"),
    ("--text-description-on-light", "#4a5565"),
    ("--text-description-on-dark", "#d4d4d8"),
    ("--text-keycap-on-light", "#101828"),
    ("--text-keycap-on-dark", "#101828"),
    ("--text-disabled-on-light", "#99a1af"),
    ("--text-disabled-on-dark", "#71717a"),
    ("--text-on-strong", "var(--text-body-on-dark)"),
    ("--tooltip-background", "#000000"),
    ("--tooltip-text-color", "#ffffff"),
    ("--tooltip-keycap-background", "#525252"),
    ("--tooltip-keycap-text-color", "#ffffff"),
    ("--icon-color-primary", "#1e2939"),
    ("--icon-color-secondary", "#6a7282"),
    ("--icon-color-faint", "#99a1af"),
    ("--fill-color-strong-on-light", "#1e2939"),
    ("--fill-color-strong-on-dark", "#f4f4f5"),
    ("--fill-color-subtle-on-light", "#f3f4f6"),
    ("--fill-color-subtle-on-dark", "#27272a"),
    ("--fill-color-soft-on-light", "#e5e7eb"),
    ("--fill-color-soft-on-dark", "#3f3f46"),
    ("--fill-color-medium-on-light", "#d1d5dc"),
    ("--fill-color-medium-on-dark", "#52525b"),
    ("--fill-color-dark", "#1e2939"),
    ("--fill-color-strong", "#1e2939"),
    ("--fill-color-subtle", "#f3f4f6"),
    ("--fill-color-soft", "#e5e7eb"),
    ("--fill-color-medium", "#d1d5dc"),
    ("--border-color-default", "#e5e7eb"),
    ("--border-color-medium", "#d1d5dc"),
    ("--border-color-secondary", "#99a1af"),
    ("--border-color-strong", "#1e2939"),
    ("--graphic-line-color", "#d1d5dc"),
    ("--system-ring-selected-color", "#1e2939"),
    ("--system-ring-selected-width", "2px"),
    ("--system-ring-icon-focus-color", "#1e2939"),
    ("--system-ring-icon-focus-width", "2px"),
    ("--system-input-border-color", "#d1d5dc"),
    ("--system-input-border-width", "0.5px"),
    ("--system-input-focus-border-color", "#1e2939"),
    ("--system-input-focus-border-width", "0.5px"),
    (
        "--system-drop-ghost-shadow",
        "0 11px 15px -7px rgba(30, 41, 57, 0.2), 0 9px 46px 8px rgba(30, 41, 57, 0.12), 0 24px 38px 3px rgba(30, 41, 57, 0.14)",
    ),
    ("--button-primary-background", "#1e2939"),
    ("--button-primary-border-color", "#1e2939"),
    ("--button-primary-text-color", "#ffffff"),
    ("--button-secondary-background", "transparent"),
    ("--button-secondary-border-color", "#d1d5dc"),
    ("--button-secondary-text-color", "#1e2939"),
    ("--button-danger-background", "#e7000b"),
    ("--button-danger-border-color", "#e7000b"),
    ("--button-danger-text-color", "#ffffff"),
    ("--modal-shadow", "0 10px 40px rgba(30, 41, 57, 0.35)"),
    ("--surface-border-color", "#ffffff"),
    ("--color-mask", "#1e2939"),
    ("--system-radius-default", "0px"),
];

/// **内置 Dark 的 tokens**：Tailwind `zinc`（背景 800 / 边框 700 到 100 / 文字 50 到 500 / doc 900 / mask 950）。键集必须与 [`LIGHT_TOKENS`] 一致。
pub(super) const DARK_TOKENS: &[(&str, &str)] = &[
    ("--surface-background", "#27272a"),
    ("--text-title", "#fafafa"),
    ("--text-body", "#f4f4f5"),
    ("--text-description", "#d4d4d8"),
    ("--text-caption", "#a1a1aa"),
    ("--text-placeholder", "#71717a"),
    ("--text-disabled", "#71717a"),
    ("--text-keycap", "#101828"),
    ("--text-link", "#ff8904"),
    ("--text-danger", "#ff6467"),
    ("--text-success", "#05df72"),
    // **卡面 ink 的两套调色板**（`-on-light` / `-on-dark`）：卡片 `color` 决定的卡面极性从这里取字色，
    // 与主题无关，所以 Light / Dark 两份种子的这十个键**同值**。主题可以覆盖它们来定制卡面字色。
    ("--text-title-on-light", "#101828"),
    ("--text-title-on-dark", "#fafafa"),
    ("--text-body-on-light", "#1e2939"),
    ("--text-body-on-dark", "#f4f4f5"),
    ("--text-caption-on-light", "#6a7282"),
    ("--text-caption-on-dark", "#a1a1aa"),
    ("--text-placeholder-on-light", "#99a1af"),
    ("--text-placeholder-on-dark", "#71717a"),
    ("--text-link-on-light", "#ff6900"),
    ("--text-link-on-dark", "#ff8904"),
    ("--text-description-on-light", "#4a5565"),
    ("--text-description-on-dark", "#d4d4d8"),
    ("--text-keycap-on-light", "#101828"),
    ("--text-keycap-on-dark", "#101828"),
    ("--text-disabled-on-light", "#99a1af"),
    ("--text-disabled-on-dark", "#71717a"),
    ("--text-on-strong", "var(--text-body-on-light)"),
    ("--tooltip-background", "#3f3f46"),
    ("--tooltip-text-color", "#f4f4f5"),
    ("--tooltip-keycap-background", "#71717a"),
    ("--tooltip-keycap-text-color", "#f4f4f5"),
    ("--icon-color-primary", "#f4f4f5"),
    ("--icon-color-secondary", "#a1a1aa"),
    ("--icon-color-faint", "#71717a"),
    ("--fill-color-strong-on-light", "#1e2939"),
    ("--fill-color-strong-on-dark", "#f4f4f5"),
    ("--fill-color-subtle-on-light", "#f3f4f6"),
    ("--fill-color-subtle-on-dark", "#27272a"),
    ("--fill-color-soft-on-light", "#e5e7eb"),
    ("--fill-color-soft-on-dark", "#3f3f46"),
    ("--fill-color-medium-on-light", "#d1d5dc"),
    ("--fill-color-medium-on-dark", "#52525b"),
    ("--fill-color-dark", "#1e2939"),
    ("--fill-color-strong", "#f4f4f5"),
    ("--fill-color-subtle", "#27272a"),
    ("--fill-color-soft", "#3f3f46"),
    ("--fill-color-medium", "#52525b"),
    ("--border-color-default", "#3f3f46"),
    ("--border-color-medium", "#52525b"),
    ("--border-color-secondary", "#71717a"),
    ("--border-color-strong", "#f4f4f5"),
    ("--graphic-line-color", "#52525b"),
    ("--system-ring-selected-color", "#a1a1aa"),
    ("--system-ring-selected-width", "2px"),
    ("--system-ring-icon-focus-color", "#a1a1aa"),
    ("--system-ring-icon-focus-width", "2px"),
    ("--system-input-border-color", "#52525b"),
    ("--system-input-border-width", "0.5px"),
    ("--system-input-focus-border-color", "#a1a1aa"),
    ("--system-input-focus-border-width", "0.5px"),
    (
        "--system-drop-ghost-shadow",
        "0 11px 15px -7px rgba(0, 0, 0, 0.5), 0 9px 46px 8px rgba(0, 0, 0, 0.3), 0 24px 38px 3px rgba(0, 0, 0, 0.3)",
    ),
    // Dark 主按钮 = 墨色实底（浅色按钮底 + 深字，与 Light 的黑底白字同构）。
    ("--button-primary-background", "#f4f4f5"),
    ("--button-primary-border-color", "#f4f4f5"),
    ("--button-primary-text-color", "#18181b"),
    ("--button-secondary-background", "transparent"),
    ("--button-secondary-border-color", "#52525b"),
    ("--button-secondary-text-color", "#f4f4f5"),
    ("--button-danger-background", "#e7000b"),
    ("--button-danger-border-color", "#e7000b"),
    ("--button-danger-text-color", "#ffffff"),
    ("--modal-shadow", "0 10px 40px rgba(0, 0, 0, 0.5)"),
    ("--surface-border-color", "#f4f4f5"),
    ("--color-mask", "#000000"),
    ("--system-radius-default", "0px"),
];
