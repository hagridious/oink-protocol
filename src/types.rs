use serde::{Deserialize, Serialize};

/// **画布参考线样式**：三态（关 / 点阵 / 方格纸），三者互斥；方格纸细线 0.5px、粗线 1px。
///
/// **唯一权威是 `boards.grid_style`**；布尔列 `show_dot_grid` 只是派生镜像（老客户端与还没升级的 `.oink` 仍读它，见 [`CanvasGrid::legacy_flag`]）。读侧一律走 [`Board::grid`]。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CanvasGrid {
    /// 关（不画任何参考线）
    Off,
    /// 点阵（现状：10px 一颗灰点；`docs/contract/tokens/` 的 `.canvas-dots`）
    Dots,
    /// 方格纸（细 0.5px @10px + 粗 1px @50px；照 `references/3.webp` 的 5mm 口径）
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
    /// **两处共用**：[`Board::grid`] 与分享导入预览的 `share::ImportBoardMeta::grid`（那块板还没落库，只有一份 JSON），别在任一处手抄这条 if-else。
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

/// **header dock 最多放几枚**（含 Spotlight 入口）：服务端重排上限、store 的 pin 封顶、header 渲染共用。
pub const MAX_DOCK_BOARDS: usize = 12;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    pub id: String,
    pub name: String,
    /// 父画板 id；None = 根画板（home）。
    #[serde(default)]
    pub parent_id: Option<String>,
    /// 画板图标在父画布上的逻辑坐标（根画板为 None）。
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub w: Option<f64>,
    /// 软删除时间戳；非 None 表示在回收站。
    #[serde(default)]
    pub deleted_at: Option<i64>,
    pub sort_order: i64,
    pub created_at: i64,
    pub updated_at: i64,
    /// 画板图标背景色（右键菜单设置；None=默认封面底色）。
    #[serde(default)]
    pub color: Option<String>,
    /// 画板图标位置锁定（锁定时不可拖拽）。
    #[serde(default)]
    pub locked: bool,
    /// 是否固定到 header 右缘的 dock（右键菜单「Pin to Dock」）。
    ///
    /// 纯展示偏好，**不影响树的顺序、也不影响 Spotlight 列表**（固定项仍会被搜索到）；
    /// 回收站里的板不进 `store.boards`，恢复后自然回到 dock。
    #[serde(default)]
    pub pinned: bool,
    /// **dock 的追加顺序**：第一次固定时写 `now`，之后保持不变；取消固定清空。
    ///
    /// dock 的排列 = **Spotlight 固定第一**，固定板按这个时间升序（后固定的排右边）。
    /// 没有它就只能靠树顺序/板表顺序，那和"pin 过来的顺序"是两件事。
    #[serde(default)]
    pub pinned_at: Option<i64>,
    /// **dock 的显式顺序**（只在 `pinned = true` 时有值；Home 固定后也参与）。
    ///
    /// 第一次固定时取当前最大值 + 1，之后由拖动重排改写；`null` = 旧数据，
    /// header 回退到 `pinned_at`。它取代了"只能按固定时间追加"的旧口径。
    #[serde(default)]
    pub dock_order: Option<i64>,
    /// 画板图标叠放顺序（右键 Bring to Front / Send to Back）。
    #[serde(default)]
    pub z: f64,
    /// 画板图标内容（icon 系统）：None=灰块；"text:xxx"=文字 icon（**≤5 字符**，
    /// 见 [`TEXT_ICON_MAX_CHARS`]）；"asset:<id>"=用户上传图片（存 assets/icons/）。
    #[serde(default)]
    pub icon: Option<String>,
    /// 画布背景色 token（画布右键菜单设置；None=默认浅底）。
    #[serde(default)]
    pub canvas_bg: Option<String>,
    /// 是否显示画布点阵（画布右键菜单设置；默认 true=显示）。
    ///
    /// **它只是派生镜像**：画布参考线的**权威**是 [`Board::grid_style`]，
    /// 本字段只为"老客户端读到的仍是'有网格/没网格'"与还没升级的 `.oink` 保留（写入口自动同步）。
    /// 读侧判据一律走 [`Board::grid`]。
    #[serde(default = "default_true")]
    pub show_dot_grid: bool,
    /// **画布参考线样式**：`None`/`""` = 关、`"dots"` = 点阵、`"graph"` = 方格纸（细 0.5px + 粗 1px）。
    /// **这是唯一权威**（见 [`CanvasGrid`]）；`show_dot_grid` 由它派生。
    #[serde(default)]
    pub grid_style: Option<String>,
    /// **上次离开这块板时的画布缩放**（0.5..2.0；`None` = 没记录，打开用 1.0）。
    /// 与 `canvas_pan_x/y` 一起构成视口持久化，刷新/切回这块板时恢复。
    #[serde(default)]
    pub canvas_zoom: Option<f64>,
    /// 上次视口平移 x（CSS px；`None` = 没记录，回落 0）。
    #[serde(default)]
    pub canvas_pan_x: Option<f64>,
    /// 上次视口平移 y（CSS px；`None` = 没记录，回落 0）。
    #[serde(default)]
    pub canvas_pan_y: Option<f64>,
    /// **该画板自身的卡片数**（不含子画板），**只在列表类接口里有值**：
    /// `GET /api/boards`（活卡数）与 `GET /api/trash`（回收站板 → 已删卡数，口径与画板软删态一致）。
    /// 其它接口（`PATCH` 返回、容器预览合成行）不计算 → `None`，前端据此不显示那一行
    /// （不要用 0 冒充"未知"）。见 `docs/features/02-boards.md` / `15-trash.md`。
    #[serde(default)]
    pub card_count: Option<i64>,
}

impl Board {
    /// **画布参考线样式的唯一读入口**：权威是 `grid_style`；该字段**缺失或空**时回退布尔列
    /// （还没回填的行、没有 `grid_style` 的 `.oink`）；**给了值但认不出** → 当"关"（不猜）。
    pub fn grid(&self) -> CanvasGrid {
        CanvasGrid::resolve(self.grid_style.as_deref(), self.show_dot_grid)
    }
}

/// **方格纸小格边长**（世界单位）：细线每 20px、粗线每 5 格 = 100px。
/// 只决定参考线纹理的密度；卡片/列宽吸附仍统一 `GRID` = 10px。
pub const GRAPH_CELL: f64 = 20.0;

/// **子画板图标的占位尺寸**（图标 64×64 + 名字区按 96 高估算），画布包围盒/世界大小的口径。
pub const BOARD_ICON_W: f64 = 64.0;
pub const BOARD_ICON_H: f64 = 96.0;

/// **卡片集合的世界包围盒**（`(min_x, min_y, max_x, max_y)`；空集合 → `(MAX, MAX, MIN, MIN)`）。
///
/// **为什么放在 `types`**：`canvas` 模块整体是 `#[cfg(target_arch = "wasm32")]`，纯几何在里面原生 target 上跑不了单测，而这条规则最需要守卫（先例：`export_canvas_size`）。
///
/// `fallback_h`：没实测到高度的卡用它（调用方传 `store::UNMEASURED_CARD_H`；`types` 不能依赖 `store`，会成环，所以从参数进来）。
pub fn cards_bounds(
    cards: &[Card],
    heights: &std::collections::HashMap<String, f64>,
    fallback_h: f64,
) -> (f64, f64, f64, f64) {
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    for c in cards {
        let w = c.w.unwrap_or(DEFAULT_CARD_W);
        let h = heights.get(&c.id).copied().unwrap_or(fallback_h);
        min_x = min_x.min(c.x);
        min_y = min_y.min(c.y);
        max_x = max_x.max(c.x + w);
        max_y = max_y.max(c.y + h);
    }
    (min_x, min_y, max_x, max_y)
}

/// 画布面外扩边距（世界单位）。
pub const CANVAS_MARGIN: f64 = 16.0;

/// **画布面边界**（世界坐标）：最小 = 可见区，内容超出时按 [`CANVAS_MARGIN`] 外扩。
///
/// `current_board` 为空 = 预览：不按父板过滤子画板图标。
pub fn canvas_bounds_for(
    cards: &[Card],
    heights: &std::collections::HashMap<String, f64>,
    boards: &[Board],
    current_board: &str,
    viewport: (f64, f64),
    zoom: f64,
    fallback_h: f64,
) -> (f64, f64, f64, f64) {
    let (vw, vh) = viewport;
    let view_w = vw / zoom;
    let view_h = vh / zoom;
    let mut min_x = 0.0f64;
    let mut min_y = 0.0f64;
    let mut max_x = view_w;
    let mut max_y = view_h;
    let (cmin_x, cmin_y, cmax_x, cmax_y) = cards_bounds(cards, heights, fallback_h);
    if cmin_x != f64::MAX {
        min_x = min_x.min(cmin_x);
        min_y = min_y.min(cmin_y);
        max_x = max_x.max(cmax_x);
        max_y = max_y.max(cmax_y);
    }
    let (bmin_x, bmin_y, bmax_x, bmax_y) = if current_board.is_empty() {
        boards_bbox(boards.iter())
    } else {
        boards_bbox(boards.iter().filter(|b| b.parent_id.as_deref() == Some(current_board)))
    };
    if bmin_x != f64::MAX {
        min_x = min_x.min(bmin_x);
        min_y = min_y.min(bmin_y);
        max_x = max_x.max(bmax_x);
        max_y = max_y.max(bmax_y);
    }
    (
        min_x - if min_x < 0.0 { CANVAS_MARGIN } else { 0.0 },
        min_y - if min_y < 0.0 { CANVAS_MARGIN } else { 0.0 },
        max_x + if max_x > view_w { CANVAS_MARGIN } else { 0.0 },
        max_y + if max_y > view_h { CANVAS_MARGIN } else { 0.0 },
    )
}

/// **任意一批画板图标的包围盒**（含"只算当前画板的孩子"这类过滤场景；空 → `(MAX, MAX, MIN, MIN)`）。
pub fn boards_bbox<'a>(boards: impl Iterator<Item = &'a Board>) -> (f64, f64, f64, f64) {
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for b in boards {
        let x = b.x.unwrap_or(0.0);
        let y = b.y.unwrap_or(0.0);
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + BOARD_ICON_W);
        max_y = max_y.max(y + BOARD_ICON_H);
    }
    (min_x, min_y, max_x, max_y)
}

/// **这张卡挂着附件吗？**
///
/// 判据**只有这一处**，同一个名单不能在别处再抄一份，更不能写进 SQL（`cards WHERE kind IN ('image','file')`）：硬删画板时若只认 image，**`file` 卡的附件会泄漏**（`db.rs` 里留着那条注释）。
///
/// 依据是 `CardKind` 变体上的契约注释（`docs/contract/data/storage.md` 同源）：`Image` / `File` 的 `data = {"assetId", …}`（字节存 `assets/`）；`Draw` **不算**（`strokes` 矢量 JSON 就在 `cards.data` 里）；其余 kind 没有附件。
pub fn card_asset_id(card: &Card) -> Option<&str> {
    if !card.kind.carries_asset() {
        return None;
    }
    card.data.get("assetId").and_then(|v| v.as_str())
}

/// 卡片引用的全部真实附件（目前每种卡最多一个 `assetId`）。
/// 引用计数/清理必须用这一份，避免附件在删卡后泄漏。
pub fn card_asset_ids(card: &Card) -> Vec<&str> {
    card_asset_id(card).into_iter().collect()
}

/// URL 卡的展示变体（`kind=link` 的 `data.view`）。
///
/// `media` 是变体专属字段的容器（`provider` / `embedUrl`，未来可加），
/// 顶层只放所有 URL 卡共用的字段。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkView {
    Link,
    Video,
    Map,
}

impl LinkView {
    pub fn as_str(self) -> &'static str {
        match self {
            LinkView::Link => "link",
            LinkView::Video => "video",
            LinkView::Map => "map",
        }
    }

    /// 缺失或未知的 `view` 一律回落 link（前向兼容）。
    pub fn from_data(data: &serde_json::Value) -> Self {
        match data.get("view").and_then(|v| v.as_str()) {
            Some("video") => LinkView::Video,
            Some("map") => LinkView::Map,
            _ => LinkView::Link,
        }
    }
}

/// 一个 URL 卡应有的展示变体：只看 `data.view`。
pub fn link_view_of(card: &Card) -> LinkView {
    LinkView::from_data(&card.data)
}

impl CardKind {
    /// **URL 类卡**：只有 `link`，`data.url` 就是"这张卡指向哪里"。
    pub fn is_url_card(self) -> bool {
        self == CardKind::Link
    }

    /// 见 [`card_asset_id`]：只有这两种 kind 的 `data.assetId` 指向 `assets/` 里的真实文件。
    ///
    /// **刻意写成 `match` 而不是 `matches!` 通配套子**：加新 kind 时编译器会因不穷尽而提醒你
    /// 想一遍"它有附件吗"（与同文件的 `as_str` / `from_name` 同一手法）。
    pub fn carries_asset(self) -> bool {
        match self {
            CardKind::Image | CardKind::File => true,
            CardKind::Note | CardKind::Link | CardKind::Draw | CardKind::Table | CardKind::Ext(_) => false,
        }
    }
}

/// **叠放阶梯的"当前顶层"**。
///
/// 卡片与画板图标**共用同一把阶梯**（两边各算各的 max 会让板与卡互相重叠）；这里只留算术，**作用域由调用方给**（谁在这张画布上，就只算谁）。
pub fn top_z(cards_z: impl Iterator<Item = f64>, boards_z: impl Iterator<Item = f64>) -> f64 {
    let c = cards_z.fold(0.0, f64::max);
    let b = boards_z.fold(0.0, f64::max);
    c.max(b)
}

/// 共用阶梯的**下一个**置顶值（= 顶层 + 1；前端新建/复制卡片、服务端建板都用它）。
pub fn next_z(cards_z: impl Iterator<Item = f64>, boards_z: impl Iterator<Item = f64>) -> f64 {
    top_z(cards_z, boards_z) + 1.0
}

/// 共用阶梯的**最底层**（置底：落到本画布现有实体之下；两个方向口径一致，与 [`top_z`] 对称）。
///
/// **作用域由调用方给**（见 `store::stack::canvas_scope`）。**取全库画板的 z 是错的**：它与置顶/新建不是同一个作用域，会把东西顶到不该去的位置。**空画布 → `0.0`**。
pub fn bottom_z(cards_z: impl Iterator<Item = f64>, boards_z: impl Iterator<Item = f64>) -> f64 {
    let c = cards_z.fold(f64::MAX, f64::min);
    let b = boards_z.fold(f64::MAX, f64::min);
    let m = c.min(b);
    if m == f64::MAX { 0.0 } else { m }
}

/// **拖拽落点的插入下标**：每行 `(top, bottom)`（客户端坐标，**顺序 = 视觉顺序**）+ 指针 y → "插到第几行之前"（= 行数 = 落到末尾）。
///
/// **规则只有这一条**：拿每行中线比指针 y：中线在指针之上就插到该行之前，全在下面 → 末尾。组内成员行（`store/group.rs`）必须走这一份：落点线已共用 `.drop-line`，算法也不该分家。
pub fn insertion_index(rows: impl Iterator<Item = (f64, f64)>, y: f64) -> usize {
    rows.filter(|(top, bottom)| y > top + (bottom - top) / 2.0).count()
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardKind {
    Note,
    Image,
    Link,
    /// Word/Excel 文件卡片：data = {"assetId", "fileName", "ext"}，
    /// 字节以真实文件存放 assets/，卡片只显示图标 + 文件名。
    File,
    /// 画笔手绘卡片：data = {"w", "h", "strokes"}，w/h 为绘制区
    /// 逻辑尺寸（世界坐标），strokes 为矢量笔迹数组（[{color,width,points}]），
    /// **字节不入库**（矢量 JSON 存 cards.data，与 note 的 text 同级，见 docs/contract/data/storage.md）。
    Draw,
    /// 表格卡片（features/30-card-table.md）：二维表格，data = {"version","columns","rows"}。
    /// 行列标签由索引生成、不入库；可作 group 成员（只读）、不承载附件、没有卡面底色。
    Table,
    /// **扩展卡**：`ext:<扩展 id>:<卡片类型 id>`。字符串进程内驻留，`CardKind` 保持 `Copy`；
    /// 写入路径由 [`ext_kind_parts`] 限形，读库用 [`CardKind::from_db`] 保留坏值。
    Ext(&'static str),
}

impl CardKind {
    /// **内置 kind**（扩展 kind 不在 `ALL`）。顺序 = 统计与设置页的展示顺序；加内置 kind 时
    /// 改这里 + `as_str` / `from_name`（两者是 `match`），`src/types/tests.rs` 钉住 serde 名一致。
    pub const ALL: [CardKind; 6] = [
        CardKind::Note,
        CardKind::Image,
        CardKind::Link,
        CardKind::File,
        CardKind::Draw,
        CardKind::Table,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            CardKind::Note => "note",
            CardKind::Image => "image",
            CardKind::Link => "link",
            CardKind::File => "file",
            CardKind::Draw => "draw",
            CardKind::Table => "table",
            CardKind::Ext(raw) => raw,
        }
    }

    /// 字符串名 → kind（与 [`CardKind::as_str`] 互逆）。只认内置 kind 与合法 `ext:<id>:<type>`；
    /// 读库/反序列化用 [`CardKind::from_db`]（无损）。不叫 `from_str`：避免 `should_implement_trait`。
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "note" => Some(CardKind::Note),
            "image" => Some(CardKind::Image),
            "link" => Some(CardKind::Link),
            "file" => Some(CardKind::File),
            "draw" => Some(CardKind::Draw),
            "table" => Some(CardKind::Table),
            _ => ext_kind_parts(s).map(|_| CardKind::Ext(intern_kind(s))),
        }
    }

    /// **读库/反序列化用**：内置 kind 原样，其它字符串保留成 [`CardKind::Ext`]（无损，不降级成 note）。
    pub fn from_db(raw: &str) -> Self {
        CardKind::from_name(raw).unwrap_or_else(|| CardKind::Ext(intern_kind(raw)))
    }

    /// 是不是扩展卡（[`CardKind::Ext`]）。
    pub fn is_ext(&self) -> bool {
        matches!(self, CardKind::Ext(_))
    }

    /// **可作 Group 成员的 kind 白名单**（见 `docs/features/14-card-group.md`「组内成员」）。
    ///
    /// **Table 可以入组，但在组内是只读的**：单元格选择、编辑、行列拖动、列宽拖动与图表配置都
    /// 关掉（hover 仍生效，由 `cards::GroupMemberScope` 传给 `TableCard`；侧栏 Table 工具也随
    /// 组内选中态隐藏）。扩展卡可以入组：M1 用占位行，M2 由 manifest 的 `groupRow` 决定形态。
    ///
    /// **刻意写成白名单而非"排除几个 kind"**：加新 kind 时"能不能入组"必须是明确决定，
    /// 黑名单会让它**自动可入组**而组内又没有它的渲染形态（落成匿名空行）；组内渲染由
    /// `GroupView` 的 `render_card` 分派，加 kind 时要确认成员行里有可读形态。
    pub fn can_join_group(&self) -> bool {
        matches!(
            self,
            CardKind::Note
                | CardKind::Image
                | CardKind::Link
                | CardKind::File
                | CardKind::Draw
                | CardKind::Table
                | CardKind::Ext(_)
        )
    }
}

/// `ext:<扩展 id>:<卡片类型 id>` → `(id, type)`；形状不合规返回 `None`。
/// 规则 = `oink.ext/1` 的反 DNS id + `[a-z][a-z0-9-]{0,31}`；写入路径用它挡住随手拼的字符串。
pub fn is_extension_id(raw: &str) -> bool {
    if raw.len() > 64 {
        return false;
    }
    let mut parts = raw.split('.');
    let Some(first) = parts.next() else { return false };
    if first.is_empty() || !first.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
        return false;
    }
    if !first.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) {
        return false;
    }
    let mut count = 1;
    for part in parts {
        count += 1;
        let mut chars = part.chars();
        let Some(first) = chars.next() else { return false };
        if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
            return false;
        }
        if !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            return false;
        }
    }
    count >= 2
}

pub fn is_card_type_id(raw: &str) -> bool {
    if raw.is_empty() || raw.len() > 32 {
        return false;
    }
    let mut chars = raw.chars();
    let Some(first) = chars.next() else { return false };
    first.is_ascii_lowercase() && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn ext_kind(extension_id: &str, card_type: &str) -> String {
    format!("ext:{extension_id}:{card_type}")
}

pub fn ext_kind_parts(raw: &str) -> Option<(&str, &str)> {
    let rest = raw.strip_prefix("ext:")?;
    let (id, card) = rest.split_once(':')?;
    if card.contains(':') || !is_extension_id(id) || !is_card_type_id(card) {
        return None;
    }
    Some((id, card))
}

fn intern_kind(raw: &str) -> &'static str {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};

    static KINDS: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut kinds = KINDS
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(&known) = kinds.get(raw) {
        return known;
    }
    let leaked: &'static str = Box::leak(raw.to_owned().into_boxed_str());
    kinds.insert(leaked);
    leaked
}

impl Serialize for CardKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CardKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(CardKind::from_db(&String::deserialize(deserializer)?))
    }
}

/// 扩展卡 `data` 信封的 `format`。
pub const EXT_DATA_FORMAT: u64 = 1;
pub const EXT_MAX_PAYLOAD_BYTES: usize = 256 * 1024;
pub const EXT_MAX_DATA_BYTES: usize = 512 * 1024;
/// `data.search` 的上限（宿主保存时派生；`docs/contract/data/storage.md`「扩展卡 data 信封」）：≤4 条、每条 ≤200 字符（按字符，不是字节）。
pub const EXT_SEARCH_MAX_ENTRIES: usize = 4;
pub const EXT_SEARCH_MAX_CHARS: usize = 200;

/// 校验扩展卡 `data` 信封（`format`/`payload`/`meta`/宿主键）；payload 内容与未知顶层键不在这里管。
pub fn ext_data_is_valid(data: &serde_json::Value) -> Result<(), String> {
    let Some(obj) = data.as_object() else {
        return Err("extension card data must be a JSON object".into());
    };
    if obj.get("format").and_then(serde_json::Value::as_u64) != Some(EXT_DATA_FORMAT) {
        return Err(format!("extension card data.format must be {EXT_DATA_FORMAT}"));
    }
    let Some(payload) = obj.get("payload").and_then(serde_json::Value::as_object) else {
        return Err("extension card data.payload must be a JSON object".into());
    };
    let payload_bytes = serde_json::to_vec(payload).map(|v| v.len()).unwrap_or(usize::MAX);
    if payload_bytes > EXT_MAX_PAYLOAD_BYTES {
        return Err(format!(
            "extension card payload is {payload_bytes} bytes (max {EXT_MAX_PAYLOAD_BYTES})"
        ));
    }
    if let Some(meta) = obj.get("meta") {
        let Some(meta) = meta.as_object() else {
            return Err("extension card data.meta must be a JSON object".into());
        };
        if let Some(collapsed) = meta.get("collapsed")
            && !collapsed.is_boolean()
        {
            return Err("extension card data.meta.collapsed must be a boolean".into());
        }
    }
    for key in ["source", "runId"] {
        if let Some(value) = obj.get(key)
            && !value.is_string()
        {
            return Err(format!("extension card data.{key} must be a string"));
        }
    }
    if let Some(locked) = obj.get("locked")
        && !locked.is_boolean()
    {
        return Err("extension card data.locked must be a boolean".into());
    }
    if let Some(search) = obj.get("search") {
        let Some(items) = search.as_array() else {
            return Err("extension card data.search must be an array of strings".into());
        };
        if items.len() > EXT_SEARCH_MAX_ENTRIES {
            return Err(format!(
                "extension card data.search has {} entries (max {EXT_SEARCH_MAX_ENTRIES})",
                items.len()
            ));
        }
        for item in items {
            let Some(text) = item.as_str() else {
                return Err("extension card data.search must be an array of strings".into());
            };
            if text.chars().count() > EXT_SEARCH_MAX_CHARS {
                return Err(format!(
                    "extension card data.search entry is {} characters (max {EXT_SEARCH_MAX_CHARS})",
                    text.chars().count()
                ));
            }
        }
    }
    let total = serde_json::to_vec(data).map(|v| v.len()).unwrap_or(usize::MAX);
    if total > EXT_MAX_DATA_BYTES {
        return Err(format!(
            "extension card data is {total} bytes (max {EXT_MAX_DATA_BYTES})"
        ));
    }
    Ok(())
}

/// 扩展卡写入前的统一校验：kind 形状 + `data` 信封。非扩展 kind 直接通过。
pub fn validate_ext_card(kind: &CardKind, data: &serde_json::Value) -> Result<(), String> {
    if !kind.is_ext() {
        return Ok(());
    }
    if ext_kind_parts(kind.as_str()).is_none() {
        return Err(format!("invalid extension kind `{}`", kind.as_str()));
    }
    ext_data_is_valid(data)
}

/// **撤销合并键的目标前缀**（`card:<卡 id>`）：同一张卡上的连续样式修改合并成一条撤销。
pub const CARD_REF_PREFIX: &str = "card:";

/// `card:<id>` 目标串（撤销合并键用）。
pub fn card_ref(card_id: &str) -> String {
    format!("{CARD_REF_PREFIX}{card_id}")
}

/// **本机附件 id 前缀**（`asset:<附件 id>`）：画板封面串带它，图片卡的 `data.assetId` 是裸 id。写入（`sidebar` / 服务端封面搬运）与读取（`board.rs` 渲染、服务端封面解析 / 深复制）必须用同一份，否则封面静默退回灰块。
pub const ASSET_ID_PREFIX: &str = "asset:";

/// `asset:<附件 id>`（画板封面串）。
pub fn asset_ref(asset_id: &str) -> String {
    format!("{ASSET_ID_PREFIX}{asset_id}")
}

/// 从封面串里取附件 id（不是 `asset:` 前缀 → `None`）。
pub fn asset_ref_id(icon: &str) -> Option<&str> {
    icon.strip_prefix(ASSET_ID_PREFIX)
}

/// **品牌图标 asset 的 id 前缀**（`features/37`）：封面渲染据此区分单色 SVG（mask + currentColor）与位图；只有两处消费（建 asset 时加前缀、`board.rs` 判前缀）。
///
/// 不用 payload 的 `mime`：id 随 `.oink` 导出/导入、分享快照、复制画板一起走，派生字段每条路径都要补一遍，漏一条就是深色底上看不见图标。
pub const BRAND_ASSET_PREFIX: &str = "brand-";

/// 这枚附件是不是品牌图标（见 [`BRAND_ASSET_PREFIX`]）。
pub fn is_brand_asset(asset_id: &str) -> bool {
    asset_id.starts_with(BRAND_ASSET_PREFIX)
}

/// **最近使用的 scope**（`features/37`）：v1 只有画板封面。服务端校验与前端请求共用，
/// 别在两边各写一遍字面量。
pub const RECENT_SCOPE_BOARD_ICON: &str = "board.icon";

/// **画板文字封面前缀**（`text:<内容>`）：封面串的两种形态（文字 / 图片）都由这里定义。写入（画布图标编辑、`board.rs` 两个编辑入口、侧栏封面工具、store 的默认封面）与读取（画布渲染、侧栏激活态、服务端封面搬运 / 深复制 / 导入预览）一律走下面三个函数，**不要在别处再写 `"text:"` 字面量**。
pub const TEXT_ICON_PREFIX: &str = "text:";

/// 是不是文字封面（`text:...`）。
pub fn is_text_icon(icon: &str) -> bool {
    icon.starts_with(TEXT_ICON_PREFIX)
}

/// **封面文字（`icon = "text:xxx"`）最多几个字符**：**统一 5 个**（中英文同一条，按 `chars()` 数、不是字节）。
///
/// **唯一出处**：两个封面文字输入框的 `maxlength`、输入回调里的截断、glyph 渲染前的截断都取它。
pub const TEXT_ICON_MAX_CHARS: usize = 5;

/// 按 [`TEXT_ICON_MAX_CHARS`] 截断封面文字（超过就砍掉尾部）。
pub fn truncate_text_icon(text: &str) -> String {
    text.chars().take(TEXT_ICON_MAX_CHARS).collect()
}

/// 文字封面里的文本（不是文字封面 → `None`；**空串是合法的空封面文字**）。
pub fn text_icon_value(icon: &str) -> Option<&str> {
    icon.strip_prefix(TEXT_ICON_PREFIX)
}

/// 由文本构造文字封面串；**空串策略由调用方定**（画布上"空文字"= 无封面，调用方传 `None`）。
pub fn text_icon(text: &str) -> String {
    format!("{TEXT_ICON_PREFIX}{text}")
}

/// **导入预览的伪附件 id 前缀**：`share-preview:<token>/<容器内文件名>`。服务端造（`server::share`）、前端
/// `client::asset_url` 特判成 `GET /api/import/<token>/<名>`，**唯一来源**（改一处会让预览里的图片/文件全成空盒子）。
pub const SHARE_PREVIEW_ASSET_PREFIX: &str = "share-preview:";

/// 导入预览的伪附件 id（见 [`SHARE_PREVIEW_ASSET_PREFIX`]）。
pub fn preview_asset_id(token: &str, name: &str) -> String {
    format!("{SHARE_PREVIEW_ASSET_PREFIX}{token}/{name}")
}

/// **预览里的合成画板 id 前缀**：`share-board-<容器内的板 ref>`。两条预览路径（`server::share::plan` / `server::share`）都用它当"画布上那个板图标"的 id，而组内画板成员引用也指向同一个串，**两处必须逐字一致**（不一致时同一块板会同时出现在组里和画布上）。
///
/// 与 [`SHARE_PREVIEW_ASSET_PREFIX`] 同族：都是**只存在于预览载荷里**的伪 id，进不了库。
pub const PREVIEW_BOARD_ID_PREFIX: &str = "share-board-";

/// 预览里的合成画板 id（见 [`PREVIEW_BOARD_ID_PREFIX`]），**唯一构造点**。
pub fn preview_board_id(reference: &str) -> String {
    format!("{PREVIEW_BOARD_ID_PREFIX}{reference}")
}

/// 分享 / 导入的**错误码**（`{"error":{"code","message"}}` 的 `code`）：服务端产生、前端判定，**同一批字符串只能在这里写一次**。
/// 两端各写一份时改一边不会报错，只会静默退化成「通用失败」文案，或让"超限"失去可操作的解释。
pub mod share_error {
    /// 画板不存在 / 在回收站
    pub const NOT_FOUND: &str = "NOT_FOUND";
    /// 合计超过上限（413）
    pub const TOO_LARGE: &str = "SHARE_TOO_LARGE";
    /// 超出结构化上限（板数 / 卡数，413）
    pub const LIMITS_EXCEEDED: &str = "SHARE_LIMITS_EXCEEDED";
    /// 容器格式不认识 / 解析失败
    pub const FORMAT_UNKNOWN: &str = "SHARE_FORMAT_UNKNOWN";
    /// 内容哈希对不上
    pub const ID_MISMATCH: &str = "SHARE_ID_MISMATCH";
    /// `boards[]` 的 ref / parent 不合法
    pub const BOARD_REF: &str = "SHARE_BOARD_REF";
    /// 解包安全白名单拦下（zip slip / 重复路径 / 非白名单条目）
    pub const UNSAFE_ENTRY: &str = "SHARE_UNSAFE_ENTRY";
    /// 服务端自身问题（500）
    pub const INTERNAL: &str = "INTERNAL";
    /// 待确认的导入太多（429）：客户端映射成「先确认 / 放弃上一个」
    pub const TOO_MANY_PENDING: &str = "TOO_MANY_PENDING_IMPORTS";
    /// 连不上分享服务（503）：离线、DNS、TLS、超时
    pub const LINK_OFFLINE: &str = "SHARE_LINK_OFFLINE";
    /// 分享服务限流（429）
    pub const LINK_RATE_LIMITED: &str = "SHARE_LINK_RATE_LIMITED";
    /// 分享服务拒绝（502）：格式 / 额度 / 上游故障
    pub const LINK_REJECTED: &str = "SHARE_LINK_REJECTED";
}

/// **MCP 工具执行错误**的 `code`（`tools/call` 结果里 `structuredContent.error.code`）：**协议错误**走 JSON-RPC error，**执行错误**走 `isError: true` 的 result（MCP 规范「Error Handling」）。
///
/// 与 [`share_error`] 同理：这批串模型会读到、要能据此自纠，**只能在这里写一次**（闸门 `check_id_namespaces` 会挡下散落的字面量）。
pub mod tool_error {
    /// 一次调用影响的卡片数超过上限（规格 `features/25`：默认 100），模型据此自己拆小
    pub const LIMIT_EXCEEDED: &str = "AGENT_LIMIT_EXCEEDED";
    /// 没有"当前板"（用户从没打开过任何画板，且这次调用没给 `board_id`）
    pub const NO_BOARD: &str = "NO_BOARD";
    /// 参数形状不对（缺必填、类型不符、空数组…）
    pub const BAD_ARGUMENTS: &str = "BAD_ARGUMENTS";
    /// 不认识的卡片 kind
    pub const BAD_KIND: &str = "BAD_KIND";
    /// 目标不存在（卡 / 附件 / 画板）
    pub const NOT_FOUND: &str = "NOT_FOUND";
    /// `read_table` / `write_table` 指向的不是 Table 卡
    pub const NOT_A_TABLE: &str = "NOT_A_TABLE";
    /// 读库失败
    pub const DB: &str = "DB";
    /// 读写附件文件失败
    pub const IO: &str = "IO";
    /// 落库被写核心拒绝（几何/数据不合法、撞 id…），`message` 里带原始原因
    pub const WRITE: &str = "WRITE";
    /// **这一组被关掉了**（设置页的"只读 / 可写"开关，或脚本直接设的 `read`/`write`/`delete` 字段）：告诉模型"别再试，去让用户开"
    pub const DISABLED: &str = "DISABLED";
    /// **工具调用太频繁**（规范 Security Considerations 的 MUST「Rate limit tool invocations」）：
    /// 一次突发用完了配额 → 让模型按提示退避（`message` 里带"等多少毫秒"）
    pub const RATE_LIMITED: &str = "RATE_LIMITED";
    /// **条件写失败**（`write_table` 带了过期的 etag）：这份内容在别处被改过，
    /// 让模型重新读再写，别拿过期副本覆盖别人的改动。
    pub const PRECONDITION_FAILED: &str = "PRECONDITION_FAILED";
    /// **这个服务商/模型不支持联网搜索**（联网搜索插件；`docs/notes/web-search.md §7`）。
    ///
    /// 与 `SEARCH_FAILED` 分开是**刻意的**：这一档要模型"换做法"，那一档要它"可以重试"；混成一个码就分不清该换路还是该重试。
    pub const SEARCH_UNSUPPORTED: &str = "SEARCH_UNSUPPORTED";
    /// **搜索临时失败**（连不上 / 超时 / 被拒 / 响应读不动）：可以重试，不必换做法。
    pub const SEARCH_FAILED: &str = "SEARCH_FAILED";
    /// **动作执行失败**（插件 `invoke` 抛错 / 动作链断了）：动作没有完成。
    pub const ACTION_FAILED: &str = "ACTION_FAILED";
    /// **动作超时**（宿主 2s 没有拿到结果）：动作可能仍在跑，但调用方不等了。
    pub const ACTION_TIMEOUT: &str = "ACTION_TIMEOUT";
    /// **没有这个动作**（卡的类型不声明它 / 扩展未安装 / 控制器没有 `invoke`）。
    pub const NOT_SUPPORTED: &str = "NOT_SUPPORTED";
    /// **没有可执行动作的界面**（没有页面订阅事件流）：动作必须由 UI 里的插件执行。
    pub const UI_UNAVAILABLE: &str = "UI_UNAVAILABLE";

    /// **全部工具错误码**（给 `tools/list` 的 `outputSchema` 当 `enum`、给自检当清单用）。顺序 = 文档顺序；**新增码时必须同时加进来**（`mcp/tests.rs` 有一条自检盯着「常量数 == 清单长度」）。
    /// 只放**引用**不放字面量：错误码的字符串仍然只在本模块出现一次（闸门 `check_id_namespaces`）。
    pub const ALL: [&str; 18] = [
        LIMIT_EXCEEDED,
        NO_BOARD,
        BAD_ARGUMENTS,
        BAD_KIND,
        NOT_FOUND,
        NOT_A_TABLE,
        DB,
        IO,
        WRITE,
        DISABLED,
        RATE_LIMITED,
        PRECONDITION_FAILED,
        SEARCH_UNSUPPORTED,
        SEARCH_FAILED,
        ACTION_FAILED,
        ACTION_TIMEOUT,
        NOT_SUPPORTED,
        UI_UNAVAILABLE,
    ];
}

/// **`/ops` 端点层**的错误码（写核心自己的码在 `agent::ops::ApplyError::code()`）。
///
/// 与 [`share_error`] / [`tool_error`] 同理：这些串前端/模型会读到，**只能在这里写一次**。
pub mod ops_error {
    /// **同一个 `Idempotency-Key` 用在内容不同的请求上**：IETF 草案
    /// [draft-ietf-httpapi-idempotency-key-header](https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/)
    /// §2.2 要求 payload 不同就 MUST NOT 复用；我们**明确拒绝**（409、一个字节都不写），而不是静默回放上一次的响应。
    pub const IDEMPOTENCY_REUSED: &str = "IDEMPOTENCY_REUSED";
}

pub mod annotation;
pub mod card_data;
pub mod contact;
pub mod groups;
pub mod rich;
pub mod tidy;
pub use annotation::*;
pub use contact::*;
pub use groups::*;

/// 服务端默认监听端口（本地工具，只绑 127.0.0.1；见 `docs/product/scope.md`「平台范围」）。
///
/// **前后端共用**：服务端 `--port` 的默认值，前端在拿不到 `location.origin()` 时用它兜底（`client::origin`）。两处各写一次字面量时，改一处会出现"页面去打没人监听的端口"。
pub const DEFAULT_PORT: u16 = 8077;

/// 卡片默认宽（除 group 外所有带盒子的卡：note / image / link / file / draw / table）。
///
/// **统一 300**（用户："group 默认宽度为 340，其他为 300"）。group 走 [`GROUP_DEFAULT_W`]；draw 的宽 = 笔迹裁剪包围盒。侧栏创建工具、服务端 agent 落点、导入/粘贴与渲染兜底都引这些常量，另写数值会让同一类卡出现两种宽度。
pub const DEFAULT_CARD_W: f64 = 300.0;

/// group 容器默认宽（比普通卡宽 20px：成员区要容下 300 的成员卡而不显得局促）。
pub const GROUP_DEFAULT_W: f64 = 340.0;

/// 卡片**通用缩放手柄**的最小宽度（单一来源）：其余卡 180 / image 30 / draw 30 / group 220；move/up 都按类型算，避免两处漂移。
/// Table 也走通用手柄，但宽高上限 = 内容总宽/总高。
pub fn card_min_w(kind: CardKind) -> f64 {
    match kind {
        CardKind::Image => 30.0,
        // Draw 画笔卡最小宽 30（10 的倍数，随画布网格；高度随比例自适应）
        CardKind::Draw => 30.0,
        _ => 180.0, // note / link / file
    }
}

/// 各 kind 的**默认卡宽**（新建 / 粘贴 URL / 导入共用一份口径）：
/// group 340、table 300，其余带盒子的卡 300；draw 的实际宽由笔迹包围盒决定。
pub fn card_default_w(kind: CardKind) -> f64 {
    match kind {
        CardKind::Table => table::DEFAULT_TABLE_W,
        _ => DEFAULT_CARD_W,
    }
}

/// 画板图标（子画板在父画布上那块）的默认宽，`POST /api/boards` 与 MCP 的 `create_board` 同用：glyph 固定 64×64（`src/board.rs`），这个宽度是它在父画布上占的**落点范围**，也是"新板放在现有内容右侧"的计算依据。
pub const DEFAULT_BOARD_W: f64 = 160.0;

/// 画布缩放上下限（前端滚轮/键盘、服务端视口校验共用这一份）。
pub const CANVAS_ZOOM_MIN: f64 = 0.5;
pub const CANVAS_ZOOM_MAX: f64 = 2.0;

/// 画布缩放**落库精度**：一位小数（1 / 1.1 / 1.2 / 2.1 …）。
/// 实时滚轮/捏合仍可连续缩放；只在保存到 `boards.canvas_zoom` 与重新载入时量化，
/// 避免库里出现 1.0020516323065198 这种噪声值。
pub fn zoom_to_tenth(zoom: f64) -> f64 {
    (zoom * 10.0).round() / 10.0
}

// ───────────── 本地文件类型白名单与判定（唯一来源） ─────────────
//
// 这张白名单只能有一份：sidebar 的处理器判定与 `<input accept>` 串、undo 的粘贴判定、`cards/file.rs` 的
// 「双击外部打开」、分享容器导入都从它派生（抄多份的代价是真的：`.bmp`/`.avif` 只在一边认得，见 `src/mime.rs` 的模块注释）。
// `src/types/tests.rs` 把 `accept` 串**逐字节**钉住：顺序与 `.avif` 的缺席都是行为的一部分。

/// Office / PDF → `file` 卡（`docs/features/09-card-file.md`）。顺序 = `accept` 串顺序，
/// 且**恰好**是下面四个图标族群按顺序拼接（`src/types/tests.rs` 有断言钉住）。
pub const OFFICE_EXTS: [&str; 7] = ["doc", "docx", "xls", "xlsx", "ppt", "pptx", "pdf"];
/// `file` 卡的图标族群（`cards/file.rs` 据此选 Word 图标）。四族之和 = [`OFFICE_EXTS`]。
pub const WORD_EXTS: [&str; 2] = ["doc", "docx"];
/// 见 [`WORD_EXTS`]（Excel 图标）。
pub const EXCEL_EXTS: [&str; 2] = ["xls", "xlsx"];
/// 见 [`WORD_EXTS`]（PowerPoint 图标）。
pub const PPT_EXTS: [&str; 2] = ["ppt", "pptx"];
/// 见 [`WORD_EXTS`]（PDF 图标）。
pub const PDF_EXTS: [&str; 1] = ["pdf"];
/// Markdown → `note` 卡（服务端转 canonical `content`）。
pub const MARKDOWN_EXTS: [&str; 2] = ["md", "markdown"];

/// `.md` / `.txt` **文件导入**的单文件上限（按原始字节；不是 note 正文的全局上限）。
pub const NOTE_IMPORT_MAX_BYTES: usize = 512 * 1024;
/// 纯文本 → `note` 卡（`docs/features/04-card-note.md`）。
pub const TEXT_EXTS: [&str; 1] = ["txt"];
/// CSV → `table` 卡（`docs/features/30-card-table.md`）。
pub const CSV_EXTS: [&str; 1] = ["csv"];
/// CSV 导入上限；与 md/txt 同为 512KB（同一个值的唯一来源仍是 [`NOTE_IMPORT_MAX_BYTES`]）。
pub const TABLE_IMPORT_MAX_BYTES: usize = NOTE_IMPORT_MAX_BYTES;
/// 图片 → `image` 卡。**刻意不含 `avif`**：`accept` 串今天没有它，而 `image/*` 的
/// mime 兜底仍能收（`avif` 是「只走 mime」的类型），加进表里会改变 `accept` 字节。
pub const IMAGE_EXTS: [&str; 7] = ["png", "jpg", "jpeg", "gif", "webp", "svg", "bmp"];
/// board 分享容器 `.oink`：Upload / 粘贴的**导入预览**入口，不建卡（`features/21`）。
pub const SHARE_CONTAINER_EXT: &str = "oink";

/// 扩展名归一（去空白 + 小写）；判定统一走它，免得大小写/空白在各调用点各写一遍。
fn norm_ext(ext: &str) -> String {
    ext.trim().to_ascii_lowercase()
}

/// 是否 Office / PDF（`file` 卡类型）。
pub fn is_office_ext(ext: &str) -> bool {
    OFFICE_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 Word 族群（`file` 卡的 Word 图标）。
pub fn is_word_ext(ext: &str) -> bool {
    WORD_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 Excel 族群（`file` 卡的 Excel 图标）。
pub fn is_excel_ext(ext: &str) -> bool {
    EXCEL_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 PowerPoint 族群（`file` 卡的 PPT 图标）。
pub fn is_ppt_ext(ext: &str) -> bool {
    PPT_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 PDF（`file` 卡的 PDF 图标）。
pub fn is_pdf_ext(ext: &str) -> bool {
    PDF_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 Markdown（`.md` / `.markdown` 文件；导入后落 note）。
pub fn is_markdown_ext(ext: &str) -> bool {
    MARKDOWN_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否纯文本（`note` 卡类型；判定处仍须先排除 Markdown，见 [`upload_kind`]）。
pub fn is_text_ext(ext: &str) -> bool {
    TEXT_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 CSV（`table` 卡类型）。
pub fn is_csv_ext(ext: &str) -> bool {
    CSV_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否图片（`image` 卡类型；`image/*` 的 mime 兜底在 [`upload_kind`] 里）。
pub fn is_image_ext(ext: &str) -> bool {
    IMAGE_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 board 分享容器 `.oink`（导入预览，不建卡）。
pub fn is_share_container_ext(ext: &str) -> bool {
    norm_ext(ext) == SHARE_CONTAINER_EXT
}

/// 文件选择器的 `accept` 值：**由上面几张表拼出**（不手抄第二份字面量）。
///
/// 顺序固定 = Office → Markdown → 文本 → CSV → 图片 → `.oink`，**逐字节**就是浏览器的 `accept`
/// （`src/types/tests.rs` 的断言钉住）。
pub fn upload_accept_attr() -> String {
    let mut exts: Vec<&str> = Vec::new();
    exts.extend(OFFICE_EXTS);
    exts.extend(MARKDOWN_EXTS);
    exts.extend(TEXT_EXTS);
    exts.extend(CSV_EXTS);
    exts.extend(IMAGE_EXTS);
    exts.push(SHARE_CONTAINER_EXT);
    exts.iter().map(|e| format!(".{e}")).collect::<Vec<_>>().join(",")
}

/// 本地文件（侧栏 Upload / 系统粘贴）的**分类结果**。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadKind {
    /// `.oink` board 分享容器 → 导入预览（不建卡）
    ShareContainer,
    /// → `note` 卡（Markdown 文本，标题取文件名）
    Markdown,
    /// → `note` 卡
    Text,
    /// → `table` 卡
    Csv,
    /// → `image` 卡
    Image,
    /// → `file` 卡
    Office,
    /// 其余一律拒绝
    Unsupported,
}

/// 按扩展名 + mime 分类（侧栏 Upload 与系统粘贴共用的**唯一判定**）。
///
/// mime 只做兜底（与 `accept` 串同口径）：图片 `image/*`、纯文本 `text/plain`、CSV `text/csv`。**Markdown 必须先判**：部分平台（如 Windows 注册表）把 `.md` 的 mime 也报成 `text/plain`，先判 txt 会丢掉 Markdown 的扩展名信息（标题/导入口径仍需要它）。
pub fn upload_kind(ext: &str, mime: &str) -> UploadKind {
    if is_share_container_ext(ext) {
        return UploadKind::ShareContainer;
    }
    if is_markdown_ext(ext) {
        return UploadKind::Markdown;
    }
    if is_text_ext(ext) || mime.starts_with("text/plain") {
        return UploadKind::Text;
    }
    if is_csv_ext(ext) || mime.starts_with("text/csv") || mime == "application/csv" {
        return UploadKind::Csv;
    }
    if is_office_ext(ext) {
        return UploadKind::Office;
    }
    if is_image_ext(ext) || mime.starts_with("image/") {
        return UploadKind::Image;
    }
    UploadKind::Unsupported
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: String,
    pub board_id: String,
    pub kind: CardKind,
    pub x: f64,
    pub y: f64,
    pub w: Option<f64>,
    pub h: Option<f64>,
    pub color: Option<String>,
    pub z_index: i64,
    pub data: serde_json::Value,
    /// 软删除时间戳；非 None 表示在回收站中。
    #[serde(default)]
    pub deleted_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Card {
    /// 从 data JSON 读取 note 文本（其他类型返回空串）。
    pub fn text(&self) -> String {
        self.data.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    pub id: String,
    pub filename: String,
    pub mime: String,
    pub size: i64,
    pub created_at: i64,
    /// **附件版本戳**（schema v4）：每次覆盖字节 +1，对外表现为 `ETag`
    /// （`GET /api/assets/{id}` 回、`PUT` 用 `If-Match` 带回来），与 `boards.rev` 同一口径，
    /// 让"两个写者同时改一份文档"从"谁后写谁赢"变成"后写的那个拿 412"。
    pub rev: i64,
}

/// 品牌图标的一条搜索结果（`GET /api/brand/search`，`features/37`）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BrandItem {
    pub source: String,
    pub slug: String,
    pub title: String,
    /// 预览地址**由服务端给**（带版本号），客户端不许拼。
    pub preview_url: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct BrandItems {
    pub items: Vec<BrandItem>,
}

/// `POST /api/brand/{source}/{slug}/asset` 的响应。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BrandAsset {
    pub asset_id: String,
    pub mime: String,
    pub size: i64,
}

/// 最近使用的**图标**（`GET /api/recents?scope=board.icon`）：直接给可渲染的条目 + 使用时间。
/// 颜色 recents 是另一个 scope、另一套形状（同一个端点按 scope 返回）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecentBrand {
    #[serde(flatten)]
    pub item: BrandItem,
    pub used_at: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentBrands {
    pub items: Vec<RecentBrand>,
}

/// 回收站内容：软删除的画板（含子树）与卡片。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TrashPayloads {
    pub boards: Vec<Board>,
    pub cards: Vec<Card>,
    #[serde(default)]
    pub groups: Vec<Group>,
}

/// 全局搜索**一条卡片命中**（`GET /api/search`，features/24-search.md）。
///
/// **只带面板要显示的东西**：`title` 取命中字段里最有标题感的（link/video 的 title、file 的 fileName、note 的 title），取不到才退化成 `snippet`；`snippet` 是围绕命中位置截出的一小段原文（按字符截，**主行已包含它时为 `None`**）。
///
/// `matchAt` / `matchLen` = 关键词在 **`title`** 里的字符区间（只给**首个**命中；主行不含关键词时 `matchAt = 0` 且该区间不等于关键词，面板据此不高亮）。`snippetAt` / `snippetLen` 同理，但区间在 **`snippet`** 里、与主行无关。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchCardHit {
    pub id: String,
    pub kind: CardKind,
    pub title: String,
    #[serde(default)]
    pub snippet: Option<String>,
    pub match_at: usize,
    pub match_len: usize,
    #[serde(default)]
    pub snippet_at: usize,
    #[serde(default)]
    pub snippet_len: usize,
}

/// 全局搜索**一块画板的命中分组**（面板下半部每个条目 = 一块板，板下面列它命中的卡；group 是独立实体，不混进 `SearchCardHit`）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchGroupHit {
    pub id: String,
    pub title: String,
    pub match_at: usize,
    pub match_len: usize,
}

/// `path` = 这块板在导航栏面包屑里的可读路径（`["Home", "工作"]`，含自己），由服务端按 `parent_id` 链拼好，前端不做层级查询（客户端只有扁平列表）。
/// `icon` / `color` = 画板自己的封面与底色（`boards.icon` / `boards.color` **原样搬运**）；`childBoards` = 这块板下**活的**子画板数。见 `features/24-search.md`「外观」。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchBoardGroup {
    pub board_id: String,
    pub name: String,
    pub path: Vec<String>,
    /// 画板封面（`boards.icon` 原样；`None` = 默认灰块）
    #[serde(default)]
    pub icon: Option<String>,
    /// 画板图标底色 token（`boards.color` 原样；`None` = 默认灰）
    #[serde(default)]
    pub color: Option<String>,
    /// 这块板下活的子画板数（分组元信息行「N boards」）
    #[serde(default)]
    pub child_boards: usize,
    /// **板名本身**命中了关键词（面板把"板名命中、板内无卡命中"的板也列出来）。
    pub name_hit: bool,
    pub cards: Vec<SearchCardHit>,
    /// 这块板上命中的分组（标题匹配）。
    #[serde(default)]
    pub groups: Vec<SearchGroupHit>,
}

/// 搜索关键词的长度上限（**按字符**）。
///
/// **单一来源**：服务端按它截断后**原样回显** `query`，前端拿回显跟输入框比对，才知道"这包结果是不是当前这次搜索的"（`src/search.rs` 的 `fresh`）；两边口径不一致时超长查询的 `query` 永远对不上 → 面板一片空白。放在 `types.rs` 因为前端 wasm 也够得着。
pub const SEARCH_QUERY_MAX: usize = 200;

/// 关键词按**字符**截到 [`SEARCH_QUERY_MAX`]，**服务端与前端共用的唯一实现**（byte 截断会把 UTF-8 切坏）。
pub fn truncate_query(query: &str) -> String {
    query.chars().take(SEARCH_QUERY_MAX).collect()
}

/// 把卡片的 `data` 当**对象**可变借用：不是对象就先换成空对象（`data` 契约恒为对象）。
///
/// `store::note::save_note_content` 与 `store::card::save_card_fields` 共用这一份，别在别处再写 `is_object()` 兜底 + `unwrap()`；这里的 `expect` 紧跟刚做的归一，逻辑上不可达。
pub fn ensure_object(data: &mut serde_json::Value) -> &mut serde_json::Map<String, serde_json::Value> {
    if !data.is_object() {
        *data = serde_json::Value::Object(serde_json::Map::new());
    }
    data.as_object_mut().expect("ensure_object 刚把 data 归一成对象")
}

/// `totalHits` = **能展示的命中条数**（板名命中的板不计入、只在 `data` 技术字段里出现关键词的卡也不计入）；超过搜索侧的上限时它就是那个上限值，并由 `truncated` 表明"还有更多"，面板据此提示用户把关键词写精确一点。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub query: String,
    pub total_hits: usize,
    pub truncated: bool,
    pub boards: Vec<SearchBoardGroup>,
}

/// 用户 profile（单用户本地工具，settings 表主存 + 本人 contact；头像字节在 assets/profiles/，库只存引用；前端内存信号 `store.profile`，**无 localStorage**）。
/// name / email / avatar 来自本人联系人（`contact_id`），其余是 settings 列。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub avatar: String,
    /// 本人在 `contacts` 的 id（空串 = 未设置；设置页身份字段写的就是这一行）。
    #[serde(default)]
    pub contact_id: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub font_en: String,
    #[serde(default)]
    pub font_cn: String,
    /// 当前外观主题 id：`light` / `dark` / `custom`（默认 `light`）。
    /// 空串 = 调用方没带，读回时归一为 `light`。
    #[serde(default)]
    pub theme: String,
    /// 最后成功打开的画板 id（下次打开回到上次的画板）：空串 = 未记录（启动回落根画板）。写路径只有 `POST /api/profile/last-board`（整行 PUT 不会覆盖它）。
    /// 规格见 features/02「启动恢复」，机制见 docs/notes/mechanisms/groups-brush-and-docs.md §23。
    #[serde(default)]
    pub last_board_id: String,
    #[serde(default = "default_agent_inspector_width")]
    pub agent_inspector_width: f64,
}

fn default_agent_inspector_width() -> f64 {
    400.0
}

// ---------------------------------------------------------------- 图片栅格化的画布尺寸上限

/// canvas 的**面积上限**（Chrome 约 268M 像素，取 250M 留余量）。
pub const EXPORT_MAX_PIXELS: f64 = 250_000_000.0;
/// canvas 的**单边上限**（Chrome 是 65535；取 32768 留足余量，仍远大于任何正常板）。
pub const EXPORT_MAX_EDGE: f64 = 32_768.0;

/// **图片栅格化的画布尺寸**（纯函数 → 原生单测）：世界包围盒 + 请求倍率 → `(有效倍率, 宽, 高)`。
///
/// - 倍率只会**往下**收（没触到上限时原样返回）；上限取面积 [`EXPORT_MAX_PIXELS`] 与单边 [`EXPORT_MAX_EDGE`] 更紧的那条（只守面积的话，"又长又窄"的板照样建不出 canvas）。
/// - **允许收到 1.0 以下**：大而分散的板导成一张小图，也比按超限尺寸建 canvas（`toBlob` 失败或挂到 20s 超时）强。**别把倍率钳回 ≥1.0**：那等于对"世界包围盒本身超限"的板（卡片离原点约 1.6 万 px 以上就会）没有保护。
pub fn export_canvas_size(world_w: f64, world_h: f64, scale: f64) -> (f64, u32, u32) {
    let world_w = world_w.max(1.0);
    let world_h = world_h.max(1.0);
    let cap = (EXPORT_MAX_PIXELS / (world_w * world_h))
        .sqrt()
        .min(EXPORT_MAX_EDGE / world_w.max(world_h));
    // 请求倍率异常（NaN / 0 / 负数）时按 1x 处理，宁可小，也不建一张荒唐的 canvas
    let requested = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let eff = requested.min(cap);
    (eff, (world_w * eff).ceil() as u32, (world_h * eff).ceil() as u32)
}

// ---------------------------------------------------------------- 事件流（SSE）的 wire 形状

/// **MCP 端点的公开路径**（挂在 `/api` 下），**唯一来源**：HTTP 配置片段（`routes::mcp`）、stdio 桥拼的地址、凭据判定（`auth::requires_token` 用 [`MCP_SUB_PATH`]）都从它来（各写一遍字面量时，路由一改就会有两条路悄悄指向 404）。
///
/// **路由表那行仍写 `/mcp` 字面量**（`server/mod.rs`）：`docs/contract/api/` 的端点表由 `check_docs` 从 `.route("…")` 的**字面量**里解析；换成常量闸门就看不到这条路由，改路径时两处要一起改。
pub const MCP_PATH: &str = "/api/mcp";
/// `MCP_PATH` 去掉 `nest("/api")` 前缀之后的形态，`auth::requires_token` 拿到的路径长这样。
pub const MCP_SUB_PATH: &str = "/mcp";

// **为什么这三个类型和三个事件名住在这里**：它们是**两端共用的契约**，服务端 `server::events` 发、客户端 `store::events` 收。
// 两边各写一份时，服务端改个字段名**编译期毫无反应**，客户端只会静默退化（"正在读"或"文档刷新变 no-op"）。
// 与 `Card` / `AgentSettings` / `McpClientConfig` 同一口径：**跨端 wire 形状放 `types.rs`**。

/// `cards-changed`：某块板的卡片变了（可补发，带全局 `id:`）。
pub const EVENT_CARDS_CHANGED: &str = "cards-changed";
/// `agent-activity`：一次 MCP 工具调用的开始/结束（**不进补发环**）。
pub const EVENT_AGENT_ACTIVITY: &str = "agent-activity";
/// `assets-changed`：某个附件的字节变了（**不进补发环**）。
pub const EVENT_ASSETS_CHANGED: &str = "assets-changed";
/// `boards-changed`：画板结构变了（**不进补发环**；没有 `rev`，客户端重拉整棵树）。
pub const EVENT_BOARDS_CHANGED: &str = "boards-changed";
/// `annotations-changed`：某张卡上的批注变了（**不进补发环**）。
pub const EVENT_ANNOTATIONS_CHANGED: &str = "annotations-changed";
pub const EVENT_CONTACTS_CHANGED: &str = "contacts-changed";
/// `action-request`：服务端请页面执行一次动作（**不进补发环**：只对当下有效）。
/// 页面 `POST /api/action-results/{id}` 交回结果；没有页面订阅时服务端回 `UI_UNAVAILABLE`。
pub const EVENT_ACTION_REQUEST: &str = "action-request";
/// `session-event`：**一个 Agent 会话的事件流**（规格 `features/27 §3.2`，机制 `docs/notes/agent-runtime.md §4`）。
///
/// **一条事件类型、一个带标签的载荷**：前端只订阅一个名字、按 [`ChatEvent`] 的标签分发；与 `cards-changed` / `agent-activity` / `assets-changed` 并列（**不补发、无 `id:`**：流是当下的事，重放"三分钟前的一个 token"没有意义）。
pub const EVENT_SESSION: &str = "session-event";

/// **卡片事件的来源**（`docs/contract/data/storage.md` 的来源约定，也是客户端**唯一的身份判据**）。
///
/// `user` = **本窗口自己的写**：服务端**先广播、后回响应**，所以客户端收到 `user` 的卡片事件时本地基线可能还没推进，一律**直接忽略**（结果以响应为准，每条写路径都从响应里换新 `ETag`）。`agent` = **MCP 那边的写**，只有它需要被采纳、也只有它打黄框（只认一个本地客户端窗口）。
pub const ORIGIN_USER: &str = "user";
/// 见 [`ORIGIN_USER`]：agent（MCP）的写。
pub const ORIGIN_AGENT: &str = "agent";

/// 一条 `cards-changed` 事件（SSE 的 `data:` 内容，camelCase）。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    /// 全局递增游标（= SSE 的 `id:`，也是 `Last-Event-ID` 的语义）。**两端都不进 JSON**：
    /// 服务端把它放进 SSE 的 `id:` 行，客户端从 `Last-Event-ID` 那条路拿。
    #[serde(skip)]
    pub seq: u64,
    /// 变的是哪块板
    pub board_id: String,
    /// 写完之后这块板的 `rev`（客户端据此跳过已经看到过的那一版）
    pub rev: String,
    /// [`ORIGIN_USER`] / [`ORIGIN_AGENT`]，**客户端拿它当身份判据**（只有 `agent` 会被采纳 + 打黄框）
    pub origin: String,
    /// 变化的卡片 id（新建/修改的；软删与硬删在这里也列出）
    pub changed_card_ids: Vec<String>,
    /// 变化的分组 id（新建/修改/软删/硬删）。与卡片分开，客户端据此刷新 `/canvas` 的 groups。
    #[serde(default)]
    pub changed_group_ids: Vec<String>,
}

/// **一次 agent 工具调用的"开始/结束"**（header 上的「agent 正在操作」胶囊）。
///
/// - `action` = **工具分组**（`read`/`write`/`delete`，来自 `mcp::tools` 里那份唯一映射），胶囊按它取词、**不把工具名给用户看**（`docs/contract/ui/wording.md`）；工具名仍进日志（`tool`）。
/// - `phase` = `start` / `end`：**客户端自己决定显示多久**（快调用也要"闪一下"才看得见）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentActivity {
    /// 哪块板（库级读是空串；口径见 `tools::activity_board`）
    pub board_id: String,
    /// `read` / `write` / `delete` / `annotate`（工具分组）
    pub action: String,
    /// `start` / `end`
    pub phase: String,
    /// 工具名（`create_cards`…）：给日志/调试用，界面不显示
    #[serde(default)]
    pub tool: String,
}

/// **一个附件的字节变了**：客户端重取 `GET /api/assets/{id}`；note 正文不在这里。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AssetChanged {
    /// 变的是哪份附件（= 附件卡 `data.assetId`）
    pub asset_id: String,
}

/// **画板结构变了**（`boards-changed`）：只有 `boardId`，客户端据此重拉画板树
///（名称/底色/图标/落点都在树里，不把整块画板塞进事件）。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BoardChanged {
    /// 变的是哪块板
    pub board_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AnnotationsChanged {
    pub target_kind: String,
    pub target_id: String,
    pub annotation_id: String,
    pub change: String,
    pub count: u32,
    pub origin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ContactsChanged {
    pub contact_id: String,
    pub kind: String,
}

/// **请页面执行一次动作**（`action-request`）：服务端登记 pending 后推这条，页面用
/// `POST /api/action-results/{id}` 交回结果。字段名两端共用这一份。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ActionRequest {
    pub id: String,
    pub card_id: String,
    pub action: String,
    #[serde(default)]
    pub params: serde_json::Value,
}

// ---------------------------------------------------------------- agent 设置

/// 单次工具调用可影响卡片数的**可设范围**（服务端校验用；界面**不暴露**这个数字，见下方默认值）。
pub const MIN_AGENT_CARDS_PER_CALL: usize = 5;
/// 见 [`MIN_AGENT_CARDS_PER_CALL`]。
pub const MAX_AGENT_CARDS_PER_CALL: usize = 100;
/// **默认单次上限 = 100**（= 上限本身，"开箱即用"就是最宽松的一档）。
///
/// **设置页不暴露这个数字**：它是个"拧错了会静默变差"的旋钮（调太小不报错，只让 agent 悄悄多做几轮），真正有意义的同意动作是那三个分组开关。默认值对齐 [`crate::ops::MAX_OPS`]：同一套事务 / `rev` / 事件机制下"一次 100 张一个事务"已被认为是安全的，agent 的写没有理由更保守。
/// 撞上上限时错误里带生效数字 + "拆小一点"，且这个数字写在工具描述里。**字段本身留着**（`agent.json` 与 `PUT /api/agent/settings` 照旧）：对外契约只加不减（`PRINCIPLES.md §4` 约束 16）。
pub const DEFAULT_AGENT_CARDS_PER_CALL: usize = 100;

/// **给客户端贴的那几段接入配置**（`GET /api/agent/client-config`，`docs/contract/api/`）。
///
/// **为什么由服务端生成**：可执行文件的**绝对路径**只有服务端知道（桌面版在 `.app` 里拉起同一个二进制，`oink` 不在用户 PATH 上）；端口可配（`--port`），URL 得从请求的 `Host` 取；Windows 反斜杠的 JSON 转义交给 `serde_json`。
/// **三段里都不含访问令牌**（令牌由用户自己决定要不要写进客户端配置）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpClientConfig {
    /// `mcpServers` 那段 JSON（社区通用形状：Claude Desktop / Cursor / Cline / Claude Code 的 `.mcp.json`）。
    pub json: String,
    /// Claude Code 的一行命令（`claude mcp add -s user oink -- "<可执行文件>" mcp`）。**`-s user` 不能省**：`claude mcp add` 默认作用域是 `local`（只在运行命令的那个项目里生效），而 Oink 是整机工具（`routes::mcp::client_config` 有详细理由）。
    pub claude_command: String,
    /// Streamable HTTP 的两行：端点 + 请求头（`http://127.0.0.1:<端口>/api/mcp` 与 `Authorization: Bearer <token>`）。**片段里是 `<token>` 占位符**，真令牌由用户自己复制（`?token=` 这种写法不支持，会进浏览器历史与日志）。
    pub http_snippet: String,
}

/// **访问令牌 + 它的落盘位置**（三个令牌端点共用的响应形状，`docs/contract/api/`）。
///
/// 设置页那一栏**不打码、也没有「显示 / 隐藏」**，并多一行「存放位置：<路径>」；路径只能由服务端给（数据目录会被 `--data-dir` 覆盖、桌面版跟着壳走，前端拼不出来）。`token = None` = **从没生成过**（总开关没开过），此时 `path` 仍然有效。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TokenInfo {
    /// 访问令牌本身；`None` = 还没生成过。
    pub token: Option<String>,
    /// `<数据目录>/token` 的绝对路径。
    pub path: String,
}

/// **agent 设置**（`GET/PUT /api/agent/settings`）：Settings → MCP access 那一栏的全部设置。
///
/// 三类字段，服务端角色不同：
/// - **总开关**（`enabled`）：`/api/mcp` 的第一道门，关着 → **403 `AGENT_DISABLED`**。**默认关**（[ADR-0001](../docs/decisions/0001-mcp-access-switch-split.md)）：它是用户的**同意动作**，访问令牌只是**凭据**（惰性生成、此后永续；**关闭不删令牌**）。
/// - **网关策略**（`read`/`write`/`delete`/`maxCards`/`act`/`sensitiveOk`）：服务端**强制**，关掉的组与动作工具不出现、硬调回 `DISABLED`。
/// - **兼容占位**（`followView`）：设置页已无开关，服务端归一到 true 且不参与放行判断。
///
/// 落盘在数据目录的 `agent.json`（与令牌同目录、原子写、**不入库**，见 `docs/notes/mcp.md §5.2`），是**前后端共用的一份 wire 形状**（camelCase）。整份读写，文件里**缺键 = 取默认**（`enabled` 落在"关"上，fail-closed）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentSettings {
    /// **总开关**（默认关）：用户同意"AI agent 可以接入"。关着 → `/api/mcp` 403 `AGENT_DISABLED`。
    /// 从关变开时，服务端**顺带生成**访问令牌（惰性生成；已有就沿用）。
    pub enabled: bool,
    /// 读组：`list_boards`/`current_board`/`get_board`/`get_card`/`search`
    pub read: bool,
    /// 写组：`create_cards`/`update_card`/`move_cards`/`set_card_style`
    pub write: bool,
    /// 删除组：只有 `trash_cards`（直接软删进回收站，可恢复；服务端不询问）
    pub delete: bool,
    /// **MCP 外部客户端只读**（默认关 = 可写）：只影响 `/api/mcp`，不影响 Oink 自己的 Agent。
    /// 内置 Agent 能不能写由**会话的 access** 决定（`SessionAccess`）。
    #[serde(default)]
    pub mcp_read_only: bool,
    /// **动作工具总开关**（默认开）：关掉 → 扩展动作工具不进 `tools/list`，硬调回 `DISABLED`。
    #[serde(default = "default_true")]
    pub act: bool,
    /// **放行敏感动作的扩展 id**（`actions[].sensitive` 只在这些扩展上出现在 MCP 工具面）。
    #[serde(default)]
    pub sensitive_ok: Vec<String>,
    /// 单次调用最多影响几张卡（[`MIN_AGENT_CARDS_PER_CALL`]-[`MAX_AGENT_CARDS_PER_CALL`]）。
    pub max_cards: usize,
    /// **跟随视角（固定开）**：agent 改动当前板上的卡时画布自动平移过去；用户一手动平移/缩放就暂停（下一轮重新武装），见 `docs/notes/mcp.md §5.5`。
    ///
    /// **字段只为兼容保留**：服务端读写都归一到 `true`，旧 `agent.json` 的 `false` 不再生效。跨板改动不自动切板（由胶囊点击进入）。
    pub follow_view: bool,
    /// **插件能力开关**（规格 `features/28`，机制 `docs/notes/plugins.md §4`）：`{"<能力 id>": true/false}`。
    ///
    /// 一张表而不是一排字段：加插件不必改权限结构的形状、也不必动 [`Default`]；**缺键 = 取该能力自己的 `enabled_by_default()`**（`docs/notes/plugins.md §3`）。键是能力的稳定 id（`canvas` / `web-search`…），同时进 API 与配置文件。
    ///
    /// **它借住在这份文件里，但两个接口都不归这里**（`docs/notes/plugins.md §4.1`）：**读**只有 `GET /api/plugins`（`GET /api/agent/settings` 带出它只是整份序列化的副产物，**不许**从那里读）；**写**只有 `PUT /api/plugins/{id}`。`PUT /api/agent/settings` 必须**保留**它、并**拒绝** body 里的它（两条都有单测钉住）。
    pub capabilities: std::collections::HashMap<String, bool>,
}

impl Default for AgentSettings {
    /// 默认**关总开关** + 三个分组全开 + [`DEFAULT_AGENT_CARDS_PER_CALL`] + 跟随。
    ///
    /// 总开关关：新安装必须 fail-closed（"没有令牌 = 从没启用过"，ADR-0001）；**缺 `enabled` 键也当关**，不从"令牌在不在"推断用户意图（`auth.rs::read_agent_settings`）。三个分组开关全开：总开关本身就是"我同意接入"的动作，它们是拿来**收窄**的。
    ///
    /// **`capabilities` 默认空表**：缺键 = 取该能力自己的默认值（`plugins::Snapshot::capability_enabled`），所以**这里不写任何能力名**（`docs/notes/plugins.md §3`）。
    fn default() -> Self {
        Self {
            enabled: false,
            read: true,
            write: true,
            delete: true,
            mcp_read_only: false,
            act: true,
            sensitive_ok: Vec::new(),
            max_cards: DEFAULT_AGENT_CARDS_PER_CALL,
            follow_view: true,
            capabilities: std::collections::HashMap::new(),
        }
    }
}

/// `POST /api/profile/last-board` 请求体（记「最后打开的画板」；空串 = 清除记录）。
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct LastBoardBody {
    #[serde(default)]
    pub board_id: String,
}

// ---------------------------------------------------------------- Agent 的模型连接（`llm.json`）

/// **模型协议**（规格 `docs/features/27` §4.1，机制 `docs/notes/agent-runtime.md §3.1`）。
///
/// **叫 `Protocol` 而不是 `Provider`**：它指**报文的形状**（`openai` = Chat Completions、`anthropic` = Messages），**不是"哪家服务商"**：同一家可同时提供两种形状（靠路径区分），"哪家"是 `baseUrl` 的事。用 `Provider` 会把这三件事混成一件（同类实现里 `provider` 还另指"给连接起的名字"，见 `docs/notes/web-search.md §3.0`）。**界面上写着「API protocol」**。
///
/// v1 **只做两个**，两者**语义完全一样**（工具调用 / 回结果 / 流式），差别全在**装配**：内部统一形状**以 MCP 为准**（`{name, description, input_schema}`），因为 **Anthropic 的 `input_schema` 与 MCP 的 `inputSchema` 同形**；往 OpenAI 时才包一层 `function` + 改名 `parameters`，翻译代码因此只有一处。
/// - `chatPath` 见 `server::chat::config::chat_path`（不在这里写死，免得与拼接规则分家）。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LlmProtocol {
    /// OpenAI 兼容（DeepSeek / Moonshot / Qwen / Ollama / LM Studio / OpenRouter / vLLM…）。
    /// **事实标准**，所以是默认。
    #[default]
    OpenAi,
    /// Anthropic Messages（`x-api-key` + `anthropic-version` 头；顶层 `system`；`max_tokens` 必填）。
    Anthropic,
}

/// **`llm.json` 的形状**（`docs/contract/api/` 是契约的权威，这里是唯一定义）。
/// **密钥永不回传前端**：`GET` 只回「配没配 + 尾 4 位提示」（见 `server::chat::config::ConfigView`）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LlmConfig {
    /// 哪个**协议**（缺省 = OpenAI 兼容）：指**报文的形状**，不是"哪家服务商"（`docs/notes/web-search.md §3.0.1`）。**没有旧名兼容**：这份配置随 Agent 一起引入，而 Agent 从未发版。
    #[serde(default)]
    pub protocol: LlmProtocol,
    /// 服务地址（**用户自己填**：我们不替用户选服务商）。允许带 `/v1`，也允许不带；
    /// 拼接规则 = 去掉尾部斜杠后拼路径（`server::chat::config::endpoint_for`）。
    #[serde(default)]
    pub base_url: String,
    /// 模型名（用户填；设置页可从 `GET {baseUrl}/models` 拉候选，但**候选只是便利**）。
    #[serde(default)]
    pub model: String,
    /// API Key。**只进不出**（写路径的三种语义见 `ConfigUpdate`）。
    #[serde(default)]
    pub api_key: String,
    /// 采样温度（默认 0.3：整理类任务要的是稳定，不是创意）。
    #[serde(default = "default_temperature")]
    pub temperature: f64,
    /// **单次输出上限**（请求里的 `max_tokens`；Anthropic 的顶层 `max_tokens` 是必填字段）。
    ///
    /// **必须能设**：写死 4096 时推理型模型会先把预算烧在 thinking 上，于是"一个字都没说出来"。别名 `maxTokens` 仍可读（`alias`）。
    #[serde(default = "default_max_output_tokens", alias = "maxTokens")]
    pub max_output_tokens: u32,
    /// **模型的上下文窗口**（token 数）：它决定**我们送多少历史**（`chat::context` 的窗口预算），不是请求参数：两个方言都没有"把窗口告诉服务商"这个字段。
    ///
    /// 缺省 1M。**窗口越小的模型越要靠它**：固定 40 条 / 64 KiB 与模型真实容量无关（1M 的模型被饿着，小窗口的可能被撑爆）。
    #[serde(default = "default_context_window")]
    pub context_window: u32,
    /// **联网搜索的透传档**（规格 `features/29`，机制 `docs/notes/web-search.md §3`）。
    ///
    /// 缺键 = `auto`。它与插件开关**是两件事**：插件开关管"这个能力有没有"，这一档管"这一轮的请求要不要带上服务商的服务端搜索"（用户可能留着能力，但这一轮不想带上：比如它按次计费、或会把请求路由到另一个模型）。
    #[serde(default)]
    pub search: LlmSearchMode,
    /// **搜索专用端点**（可选；空 = 与对话共用 `baseUrl`）。
    ///
    /// **为什么需要它**（`docs/notes/web-search.md §3.1` 的真端点实测）：能跑服务端搜索的是 **Anthropic 兼容**那一侧，而 OpenAI 兼容的 `chat/completions` 只会把搜索声明当**函数**调回来；"对话走 OpenAI 兼容、搜索走这家的 Anthropic 兼容地址"是**唯一不逼用户换掉对话端点**的解法。
    ///
    /// 填**基地址**（不带 `/messages`）：搜索那一趟打 `{searchBaseUrl}/v1/messages`，带 `/v1` 也认（`endpoint_for` 不重复拼）。
    #[serde(default)]
    pub search_base_url: String,
    /// **搜索自己的 API Key**（可选；空 = 与对话共用 `apiKey`）。
    ///
    /// 与 `search_base_url` 一起决定"搜索走哪条连接"：两者都空 → 聊天连接（零配置路径）；两者都有 → 独立的 Anthropic Messages 连接（固定 Anthropic 协议、复用聊天模型）；只填一个 → **也回退到聊天连接**（另一项由聊天配置补齐）。
    ///
    /// **只进不出**：写路径空串 = 保留已存的值，GET 只回"配没配"。
    #[serde(default)]
    pub search_api_key: String,
}

/// 密钥提示保留的尾字符数（`sk-…cdef`）。4 位够用户认出"是我那把"，又不足以做任何事。
const KEY_HINT_TAIL: usize = 4;

impl LlmConfig {
    /// 有没有可用的密钥（判定「配好了没」的**唯一**口径）。
    pub fn configured(&self) -> bool {
        !self.api_key.trim().is_empty() && !self.base_url.trim().is_empty() && !self.model.trim().is_empty()
    }

    /// 给界面看的**打码提示**（`sk-…cdef`）：短密钥整体打码，空密钥回空串。
    ///
    /// 只用**尾**字符：前缀往往是 `sk-`/`sk-ant-` 这类人人相同的部分，露出来没有信息量。
    pub fn key_hint(&self) -> String {
        let key = self.api_key.trim();
        if key.is_empty() {
            return String::new();
        }
        let tail: String = key
            .chars()
            .rev()
            .take(KEY_HINT_TAIL)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if key.chars().count() <= KEY_HINT_TAIL {
            // 太短：整条都算提示（反正它不可能是一把真密钥）。
            return tail;
        }
        format!("…{tail}")
    }
}

impl Default for LlmConfig {
    /// 默认：**OpenAI 兼容方言**、空连接（没配就是没配，不发请求）、温度 0.3、输出上限 4096。
    ///
    /// `base_url` 空**不等于**"有个默认地址"：我们**不替用户选服务商**（那是产品立场，`features/25`
    /// 的「不做局域网」同一类取舍）。界面上给的是**占位提示**，不是默认值。
    fn default() -> Self {
        Self {
            protocol: LlmProtocol::default(),
            base_url: String::new(),
            model: String::new(),
            api_key: String::new(),
            temperature: 0.3,
            max_output_tokens: 256 * 1024,
            context_window: 1_000_000,
            search: LlmSearchMode::Auto,
            search_base_url: String::new(),
            search_api_key: String::new(),
        }
    }
}

/// **联网搜索的透传档**（`docs/notes/web-search.md §3`）。
///
/// **只有两档可用，第三档是给"搜索专用模型"留的位置**（要额外维护"哪些模型适合搜索"，spec 已把它推后：`features/29` §7）。写全枚举，是为了让"加一档"不破坏 wire 契约。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LlmSearchMode {
    /// **默认**：方言支持带就带（`anthropic` 是官方标准；`openai` 兼容那一侧带了试，
    /// 不认就回一条可行动的话，`docs/notes/web-search.md §3` 的定论）。
    #[default]
    Auto,
    /// **不带上**：Plugins 页已无此开关；仅作为旧 `llm.json` 的兼容值保留，
    /// 搜索能力不会再因它而硬失败。
    Off,
    /// **保留值：用搜索专用模型**（与对话模型分开）。**v1 不实现**。
    ///
    /// **为什么留着而不是删掉**：这个字段在**用户能手改的** `llm.json` 里，删掉枚举变体意味着"手改过 `only` 的文件下次读取直接解析失败"，比"多一个暂时等同 `auto` 的值"糟得多。所以它**可解析、行为等同 `auto`**（服务端读配置时可自行记一条 warning，见 `docs/notes/web-search.md §3`）。
    #[serde(alias = "search-only")]
    Only,
}

impl LlmSearchMode {
    /// wire 上的取值（`auto` / `off` / `only`）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Off => "off",
            Self::Only => "only",
        }
    }

    /// 解析一个取值（`None` = 不认识）。
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "off" => Some(Self::Off),
            "only" => Some(Self::Only),
            _ => None,
        }
    }

    /// **这一轮该不该在请求里带服务端搜索声明**（`docs/notes/web-search.md §3` 的判据：只剩两样本地信息）。
    pub fn passes_through(self) -> bool {
        !matches!(self, Self::Off)
    }
}

/// 见 [`LlmConfig::temperature`]。
fn default_temperature() -> f64 {
    0.3
}

/// 见 [`LlmConfig::max_output_tokens`]。**256K**（给推理型模型留足 thinking 的余量）。
fn default_max_output_tokens() -> u32 {
    256 * 1024
}

/// 见 [`LlmConfig::context_window`]。**1M = 1 000 000**（十进制）：设置页那个框写的就是 `1M`（`tokens::format_token_count`），若按 1024² 存成 1 048 576，界面显示成 `1048576`，与用户写的不一致。
fn default_context_window() -> u32 {
    1_000_000
}

/// **侧栏上下文工具的边框口径**：边框 = 这个按钮指的东西现在在卡面上看得见。
///
/// | 工具 | 亮（有边框） | 灭（没有边框） |
/// |---|---|---|
/// | [`CardTool::Description`]（link） | Description 文本（data 键 **`description`**）非空**且**没被 `hideDescription` 隐藏 | 没有简介 / 被关掉 |
/// | [`CardTool::Description`]（image） | Description 区域展开（`hideDescription` 为 false；文字可空） | 默认隐藏 / 被关掉 |
/// | [`CardTool::Cover`]（link） | `coverUrl` 非空**且**没被 `hideCover` 隐藏 | 没抓到封面 / 被关掉 |
///
/// 纯逻辑住这里（不依赖 wasm）→ 原生单测 `types/tests.rs::card_tool_border_follows_visibility`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardTool {
    Description,
    Cover,
}

impl CardTool {
    /// 见上表：`true` = 这个按钮该带边框。
    pub fn shown_on(self, card: &Card) -> bool {
        // 空串与只有空白都算"没有"（卡面渲染出来是一片空白，亮着只会骗人）
        let has_text = |key: &str| {
            card.data
                .get(key)
                .and_then(|v| v.as_str())
                .is_some_and(|s| !s.trim().is_empty())
        };
        let hidden = |key: &str| card.data.get(key).and_then(|v| v.as_bool()).unwrap_or(false);
        // URL 卡的 Description / Cover 只属于 link face；video/map 没有这两件工具。
        if card.kind == CardKind::Link && link_view_of(card) != LinkView::Link {
            return false;
        }
        match self {
            // Image 的 Description 是"区域展开"开关（默认隐藏），有文字不是前提；
            // Link 仍保持"有简介且没隐藏才亮"。
            CardTool::Description if card.kind == CardKind::Image => !card
                .data
                .get("hideDescription")
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            CardTool::Description => has_text("description") && !hidden("hideDescription"),
            CardTool::Cover => has_text("coverUrl") && !hidden("hideCover"),
        }
    }
}

/// **色板（"卡面底色"）对哪些 kind 有意义**，侧栏 Color 工具怎么显隐就读这一条判据（约束 18③：同一件事只有一份实现；纯逻辑住这里 → 原生单测 `types::tests` 钉住）。**右键菜单不给色板**，判据只服务侧栏 Color 的显隐。
///
/// **两个 kind 不给卡面底色**（产品决定）：`video` / `map` 内容区固定白底展示媒体，着色破坏可读性；`group` 固定白底壳 + 灰底成员区，着色破坏层级，**内容区底色**走 Color 工具那条独立通道。其余 kind（note / link / image / file / draw）有。
/// **哪些卡有"从网页重取原始内容"这件事**（link/video/map 的 url 类卡，侧栏有一枚重试按钮，点后重新获取 fav/封面图/title/description 这些原始内容）。
///
/// 判据只看 kind，这三种卡存的都是**一个外链**，而 `title` / `description` / `faviconUrl` / `coverUrl` 四个字段都是从那个页面抓来的（`POST /api/fetch-meta`，服务端实现 `fetch_meta`）。**`image` / `file` 不算**：它们的字节在本地 `assets/` 里，没有"外面那份"可重取。
///
/// 前端（侧栏 Refresh 按钮）与服务端（`create_cards` 建完卡顺手抓一次）**共用这一份判据**，别再各写一个 `matches!`。
pub fn card_refetchable(kind: CardKind) -> bool {
    kind == CardKind::Link
}

/// 这三种卡里**从页面抓来的那四个字段**（顺序 = 界面上从上到下的顺序）。
///
/// 与 `server::share::url_fields` 的关系：那个是**协议白名单**（容器进出时哪些键必须 https，还包含 `embedUrl`）；这个只列**抓取会覆盖的键**。
pub const CARD_FETCHED_FIELDS: [&str; 4] = ["title", "description", "faviconUrl", "coverUrl"];

pub fn card_color_applies(kind: CardKind) -> bool {
    kind != CardKind::Table
}

/// 侧栏 Color 的判据（带 data）：URL 卡只有 `view=link` 可以换底色；video/map 固定白底。
pub fn card_color_applies_to(card: &Card) -> bool {
    if card.kind == CardKind::Link {
        link_view_of(card) == LinkView::Link
    } else {
        card_color_applies(card.kind)
    }
}

/// **没设 `color` 时，这张卡是不是真透明**（draw 的 SVG 笔迹、image 图片）。
/// 其余可上色卡片缺省是白卡。侧栏色板的“默认圈哪一枚 / 白块写什么”按它分流。
pub fn card_color_defaults_transparent(kind: CardKind) -> bool {
    matches!(kind, CardKind::Draw | CardKind::Image)
}

// 日期/日历的纯逻辑（校验、历法、分桶）：日历控件与 Table Date 单元格共用，
// 服务端只做字符串比较、不认识时区（规格 `docs/features/26-calendar.md`）。
pub mod chat;
// **再导出**：`types::ChatEvent` 这类路径保持可用，`crate::types` 一直是"wire 形状的家"，
// 拆篇只是把正文挪走、**不搬门牌**（与 `due` 那一篇同一条纪律；两个 target 的代码都照旧引用）。
pub use chat::*;
pub mod due;
// Table 卡的数据层（规格 `docs/features/30-card-table.md`）：版本、归一化、行列操作、TSV。
// **不 `pub use`**：避免 `table` 的 `Cell`/`Row` 与其它模块的通用词撞名，调用点写 `types::table::…`。
pub mod table;
// 插件那一栏的界面视图类型（规格 `docs/features/28`，机制 `docs/notes/plugins.md`）：清单 / 单项状态 / 局部更新体。
pub mod plugins;
// **再导出**：与 `chat` 同一条纪律（拆篇不搬门牌）。
pub use plugins::*;
// 设置页 Skills 的 wire 形状（features/29）：文件是技能权威，这里只描述列表/开关。
pub mod skills;
pub use skills::*;
// 通用数据面（collections / items / placements / views / events）：画布之外的 REST 主契约。
pub mod store;
pub use store::*;

#[cfg(test)]
mod tests;
