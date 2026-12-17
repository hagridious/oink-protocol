//! **Table 卡的数据层**（`cards.kind = "table"`，规格 `docs/features/30-card-table.md`）。
//!
//! 三层都是对象：`columns[]` / `rows[].cells[]` / `cell`。这样未来列类型、行高、公式、
//! 格式、图表视图都能加在已有对象里，不必改数组形状。`version` 是数据语义版本：
//!
//! - 已知键（`width` / `cells` / `value` / `type` / `align` / `color` / `version`）按本模块校验；
//! - **未知键原样保留**在 `extra` 里（旧客户端不会因为读不懂公式/格式而把字段写掉）；
//! - 更高版本整体只读（调用侧判断 [`supports_version`]），避免旧客户端按旧语义改写新表。
//!
//! 所有行列标签（A/B/C、1/2/3）都**由索引生成**，不进数据；单元格默认
//! `type=auto` / `align=left` / `color=white`，首行灰底只是创建时的 `color="gray"`。

use serde_json::{Map, Value, json};

/// 图表视图配置（`table.data.chart`，规格 `docs/features/31-table-chart-view.md`）。
/// 纯数据、无 DOM；渲染在 `oink-canvas/ui/src/chart.rs`。**不 `pub use`**，调用点写 `table::chart::…`。
pub mod chart;
/// CSV 导入（RFC 4180 的宽容解析）；导出函数 [`to_csv`] 仍在父模块。
pub mod csv;

/// 当前支持的 Table 数据语义版本。
pub const TABLE_DATA_VERSION: u32 = 1;

/// 默认新建表的行数 / 列数。
pub const DEFAULT_ROWS: usize = 4;
pub const DEFAULT_COLS: usize = 3;

/// 上限：100 行 × 20 列（规格）。超出的写入拒绝，读取侧按上限收敛。
pub const MAX_ROWS: usize = 100;
pub const MAX_COLS: usize = 20;

/// 单元格字符上限（Unicode scalar，不是字节）。
pub const MAX_CELL_CHARS: usize = 200;

/// Table 标题字符上限（Unicode scalar）。
pub const MAX_TITLE_CHARS: usize = 200;

/// 整表序列化后的上限（含未知键）。超过的写入拒绝。
pub const MAX_DATA_BYTES: usize = 512 * 1024;

/// 默认列宽 / 行高（内容盒，px）。
pub const DEFAULT_COL_W: f64 = 100.0;
/// 拖动列宽 / MCP set_column_width 的上下限（40..=1000，与 write_table 的工具描述一致）。
pub const MIN_COL_W: f64 = 40.0;
pub const MAX_COL_W: f64 = 1000.0;
/// 单行单元格的行高（内容盒，px）。
pub const CELL_H: f64 = 24.0;
/// 单元格里每多一行文本增加的高度（`text-sm leading-none` 的行盒，px）。
pub const CELL_LINE_H: f64 = 12.0;

/// ABC/1234 标签的宽/高与标签到卡片之间的间距（px）。
/// 标签在卡外，不占卡宽；这两个值只给导出包围盒/外扩口径用。
pub const LABEL_W: f64 = 20.0;
pub const LABEL_GAP: f64 = 10.0;

/// 默认 3 列的卡宽（= Σ列宽 = 300，不取整）。
pub const DEFAULT_TABLE_W: f64 = 300.0;

/// 首行默认底色 token（只是创建时的 `cell.color` 初值）。
pub const HEADER_COLOR: &str = "gray";

/// 单元格类型。未知值读取时回落 `Auto`。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellType {
    #[default]
    Auto,
    Number,
    Text,
    Date,
    /// **百分比**：值存比例（`0.25` = 25%），显示/编辑按百分数换算。
    /// 见 `docs/features/31-table-chart-view.md`「百分比单元格」。
    Percent,
}

impl CellType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Number => "number",
            Self::Text => "text",
            Self::Date => "date",
            Self::Percent => "percent",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "auto" => Some(Self::Auto),
            "number" => Some(Self::Number),
            "text" => Some(Self::Text),
            "date" => Some(Self::Date),
            "percent" => Some(Self::Percent),
            _ => None,
        }
    }

    /// 当前内容能否原样归到这种类型：Auto/Text 永远可以；Number/Percent 只收空串或
    /// 完整有限数（Percent 还接受带 `%` 的数字，供类型切换时换算）；Date 只收空串或
    /// 合法 `YYYY-MM-DD`。侧栏 Cell Type 用它把不可用的项置灰。
    pub fn accepts_value(self, value: &str) -> bool {
        match self {
            Self::Auto | Self::Text => true,
            Self::Number => value.is_empty() || parse_number(value).is_some(),
            Self::Percent => {
                value.is_empty()
                    || parse_number(value).is_some()
                    || value
                        .trim()
                        .strip_suffix('%')
                        .is_some_and(|v| parse_number(v).is_some())
            }
            Self::Date => value.is_empty() || crate::types::due::is_iso_date(value),
        }
    }

    /// 是否用数字输入过滤（Number 与 Percent）。
    pub fn numeric_input(self) -> bool {
        matches!(self, Self::Number | Self::Percent)
    }
}

/// 单元格水平对齐。未知值读取时回落 `Left`。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

impl Align {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "left" => Some(Self::Left),
            "center" => Some(Self::Center),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
}

/// 一列：v1 只有宽度，未知键保留给未来的列类型 / 格式。
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub width: f64,
    pub extra: Map<String, Value>,
}

impl Default for Column {
    fn default() -> Self {
        Self {
            width: DEFAULT_COL_W,
            extra: Map::new(),
        }
    }
}

/// 一个单元格：值 + 显示类型 / 对齐 / 底色，未知键保留给公式 / 格式。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Cell {
    pub value: String,
    pub cell_type: CellType,
    pub align: Align,
    pub color: Option<String>,
    pub extra: Map<String, Value>,
}

/// 一行：`cells` 长度恒等于列数；未知键保留给未来的行高 / 行样式。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Row {
    pub cells: Vec<Cell>,
    pub extra: Map<String, Value>,
}

/// 整表数据。`version` 只增；`extra` 保留未来的顶层字段（例如公式/格式）。
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub version: u32,
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
    /// 表格标题；空串 = 还没写标题（title 区域仍可打开，先显示 placeholder）。
    pub title: String,
    /// 标题区域是否显示。缺省 true：新表默认显示，老表缺键也显示（与 group 一致）。
    pub show_title: bool,
    /// 图表视图配置；`None` = 这张表从没配置过图表（仍是表格视图）。
    pub chart: Option<chart::ChartView>,
    pub extra: Map<String, Value>,
}

impl Default for Table {
    fn default() -> Self {
        empty_table()
    }
}

/// 空表：1×1、白底。用于读路径兜底；新建走 [`default_table`]（4×3 + 灰首行）。
pub fn empty_table() -> Table {
    Table {
        version: TABLE_DATA_VERSION,
        columns: vec![Column::default()],
        rows: vec![Row {
            cells: vec![Cell::default()],
            extra: Map::new(),
        }],
        title: String::new(),
        show_title: true,
        chart: None,
        extra: Map::new(),
    }
}

/// 新建表的默认数据：4 行 × 3 列，首行灰底，其余白底。
pub fn default_table() -> Table {
    let mut rows = Vec::with_capacity(DEFAULT_ROWS);
    for r in 0..DEFAULT_ROWS {
        let mut cells = Vec::with_capacity(DEFAULT_COLS);
        for _ in 0..DEFAULT_COLS {
            cells.push(Cell {
                color: (r == 0).then(|| HEADER_COLOR.to_string()),
                ..Cell::default()
            });
        }
        rows.push(Row {
            cells,
            extra: Map::new(),
        });
    }
    Table {
        version: TABLE_DATA_VERSION,
        columns: (0..DEFAULT_COLS).map(|_| Column::default()).collect(),
        rows,
        title: String::new(),
        // 默认显示标题带（与 group 一致）；读路径缺 `showTitle` 也按 true。
        show_title: true,
        chart: None,
        extra: Map::new(),
    }
}

/// 新建表的默认展示状态：`showTitle=true`（标题带默认显示，与 group 一致）。
///
/// 读取路径 `from_value` 缺 `showTitle` 也按 true；这里仍显式写一次，让新建卡片的数据自解释。
pub fn fill_new_table_defaults(data: &mut Value) {
    let Some(obj) = data.as_object_mut() else { return };
    if !obj.contains_key("showTitle") {
        obj.insert("showTitle".to_string(), Value::Bool(true));
    }
}

/// 当前版本是否支持这份数据（更高版本整体只读）。
pub fn supports_version(version: u32) -> bool {
    version <= TABLE_DATA_VERSION
}

/// 从卡片 `data` 宽容地读出表格：缺字段补默认，多余单元格按列数收敛，未知键保留。
///
/// 完全空的 `data`（老卡 / 手写 API）按默认 4×3 表渲染；已有行则至少保留 1×1。
pub fn from_value(value: &Value) -> Table {
    let Some(root) = value.as_object() else {
        return default_table();
    };
    let version = root
        .get("version")
        .and_then(Value::as_u64)
        .filter(|v| *v > 0)
        .unwrap_or(TABLE_DATA_VERSION as u64)
        .min(u32::MAX as u64) as u32;

    let mut columns: Vec<Column> = root
        .get("columns")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().map(column_from_value).collect())
        .unwrap_or_default();
    let mut rows: Vec<Row> = root
        .get("rows")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().map(row_from_value).collect())
        .unwrap_or_default();
    let title = root
        .get("title")
        .and_then(Value::as_str)
        .map(|s| s.chars().take(MAX_TITLE_CHARS).collect::<String>())
        .unwrap_or_default();
    let show_title = root.get("showTitle").and_then(Value::as_bool).unwrap_or(true);
    let chart = root.get("chart").and_then(chart::ChartView::from_value);

    // 完全空（没有 columns 也没有 rows）：新卡/老数据都按默认表看，避免空壳。
    // **version 照原样保留**：更高版本的只读判断不能被默认表吞掉。
    if columns.is_empty() && rows.is_empty() {
        let mut t = default_table();
        t.version = version;
        t.title = title;
        t.show_title = show_title;
        t.chart = chart;
        return t;
    }

    // 列数 = max(columns, 任何一行的 cells)，并夹在 1..=MAX_COLS。
    let widest = rows.iter().map(|r| r.cells.len()).max().unwrap_or(0);
    let cols = columns.len().max(widest).clamp(1, MAX_COLS);
    columns.resize_with(cols, Column::default);
    columns.truncate(cols);

    // 行数夹在 1..=MAX_ROWS；每行补齐/裁到列数。
    if rows.is_empty() {
        rows.push(Row::default());
    }
    rows.truncate(MAX_ROWS);
    for row in &mut rows {
        row.cells.resize_with(cols, Cell::default);
        row.cells.truncate(cols);
        for cell in &mut row.cells {
            cell.value = sanitize_cell_value(&cell.value);
        }
    }

    let mut extra = extras(root, &["version", "columns", "rows", "title", "showTitle", "chart"]);
    // 已退役的卡面视口尺寸：读到时丢弃，下一次保存不再写回。
    extra.remove("tableWidth");
    extra.remove("tableHeight");
    Table {
        version,
        columns,
        rows,
        title,
        show_title,
        chart,
        extra,
    }
}

/// 写回卡片 `data`：已知键 + 保留的未知键。`showTitle` **始终显式写**：
/// 缺键的读取口径是 `true`，隐藏态若不写 `false`，一次整表保存就会把标题带又打开。
/// 其余默认值省略。
pub fn to_value(table: &Table) -> Value {
    let mut root = table.extra.clone();
    root.insert("version".to_string(), json!(table.version));
    root.insert(
        "columns".to_string(),
        Value::Array(table.columns.iter().map(column_to_value).collect()),
    );
    root.insert(
        "rows".to_string(),
        Value::Array(table.rows.iter().map(row_to_value).collect()),
    );
    if !table.title.is_empty() {
        root.insert("title".to_string(), json!(table.title));
    }
    root.insert("showTitle".to_string(), json!(table.show_title));
    if let Some(chart) = &table.chart {
        root.insert("chart".to_string(), chart.to_value());
    }
    Value::Object(root)
}

fn column_from_value(v: &Value) -> Column {
    let Some(obj) = v.as_object() else {
        return Column::default();
    };
    let width = obj
        .get("width")
        .and_then(Value::as_f64)
        .filter(|w| w.is_finite() && *w > 0.0)
        .unwrap_or(DEFAULT_COL_W)
        .clamp(20.0, 2000.0);
    Column {
        width,
        extra: extras(obj, &["width"]),
    }
}

fn column_to_value(column: &Column) -> Value {
    let mut obj = column.extra.clone();
    obj.insert("width".to_string(), json!(column.width));
    Value::Object(obj)
}

fn row_from_value(v: &Value) -> Row {
    let Some(obj) = v.as_object() else {
        return Row::default();
    };
    let cells = obj
        .get("cells")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().map(cell_from_value).collect())
        .unwrap_or_default();
    Row {
        cells,
        extra: extras(obj, &["cells"]),
    }
}

fn row_to_value(row: &Row) -> Value {
    let mut obj = row.extra.clone();
    obj.insert(
        "cells".to_string(),
        Value::Array(row.cells.iter().map(cell_to_value).collect()),
    );
    Value::Object(obj)
}

fn cell_from_value(v: &Value) -> Cell {
    let Some(obj) = v.as_object() else {
        return Cell::default();
    };
    let cell_type = obj
        .get("type")
        .and_then(Value::as_str)
        .and_then(CellType::parse)
        .unwrap_or_default();
    let align = obj
        .get("align")
        .and_then(Value::as_str)
        .and_then(Align::parse)
        .unwrap_or_default();
    let color = obj
        .get("color")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Cell {
        value: obj
            .get("value")
            .and_then(Value::as_str)
            .map(sanitize_cell_value)
            .unwrap_or_default(),
        cell_type,
        align,
        color,
        extra: extras(obj, &["value", "type", "align", "color"]),
    }
}

fn cell_to_value(cell: &Cell) -> Value {
    let mut obj = cell.extra.clone();
    obj.insert("value".to_string(), Value::String(cell.value.clone()));
    if cell.cell_type != CellType::Auto {
        obj.insert("type".to_string(), Value::String(cell.cell_type.as_str().to_string()));
    }
    if cell.align != Align::Left {
        obj.insert("align".to_string(), Value::String(cell.align.as_str().to_string()));
    }
    if let Some(color) = &cell.color {
        obj.insert("color".to_string(), Value::String(color.clone()));
    }
    Value::Object(obj)
}

/// 严格数字解析：整串 trim 后是有限 `f64` 才算（`1e` / `NaN` / `Infinity` 不算）。
pub fn parse_number(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

/// 单元格的数值（Percent 返回存储比例 `0.25`）；非数字返回 `None`。
///
/// **尊重 Cell Type**：显式 Text / Date 即使内容长得像数字也不算数值；Number / Percent
/// 按各自语义解析，Auto 只在整串是数字时算数值。图表系列取数走这里，避免把用户明确标成
/// Text 的 `"123"` 当成销售额。
pub fn numeric_value(cell: &Cell) -> Option<f64> {
    match cell.cell_type {
        CellType::Text | CellType::Date => None,
        CellType::Auto | CellType::Number | CellType::Percent => parse_number(&cell.value),
    }
}

/// 进编辑时的控件类型：显式 Date，或 auto 识别出 ISO 日期的格，弹日历；其余是文本 input。
/// 卡片单击/回车进入编辑共用这一处判断。
pub fn edit_type(cell: &Cell) -> CellType {
    if cell.cell_type == CellType::Auto && crate::types::due::is_iso_date(&cell.value) {
        CellType::Date
    } else {
        cell.cell_type
    }
}

/// 单元格显示文本：Date 用本地短日期；Percent 把比例显示成 `25%`；其余原样。
pub fn display_value(cell: &Cell) -> String {
    match cell.cell_type {
        CellType::Date => {
            if let Some((y, m, d)) = crate::types::due::parse_date(&cell.value) {
                format!("{y}/{m}/{d}")
            } else {
                cell.value.clone()
            }
        }
        CellType::Percent => parse_number(&cell.value)
            .map(format_percent_ratio)
            .unwrap_or_else(|| cell.value.clone()),
        _ => cell.value.clone(),
    }
}

/// 双击列右缘的宽度口径：文字宽 + 单元格 chrome（1px 左边框 + 左右各 4px 内边距），
/// clamp 40..1000，**向上取整**到 10px 倍数。空列由调用方处理（不调用本函数）。
#[cfg(any(target_arch = "wasm32", test))]
pub fn fit_col_width(text_width: f64) -> f64 {
    const CELL_CHROME: f64 = 9.0;
    let needed = (text_width + CELL_CHROME).clamp(MIN_COL_W, MAX_COL_W);
    // 减 1e-6 只吃掉浮点误差，真实的 0.01px 超出仍然进下一档（严格向上取整）。
    (((needed - 1e-6) / crate::geometry::GRID).ceil() * crate::geometry::GRID).clamp(MIN_COL_W, MAX_COL_W)
}

/// 进编辑时输入框里的文本：Percent 显示百分数（`0.25` → `25`），其余原样。
pub fn edit_text(cell: &Cell) -> String {
    if cell.cell_type == CellType::Percent
        && let Some(ratio) = parse_number(&cell.value)
    {
        return format_trim(ratio * 100.0, 2);
    }
    cell.value.clone()
}

/// 编辑提交：Percent 把用户输入的百分数换回比例（`25` → `0.25`）。
/// 文本类单元格保留换行（Option/Alt+Enter），数值类只取单行。
pub fn commit_text(cell_type: CellType, text: &str) -> String {
    let clean = if matches!(cell_type, CellType::Auto | CellType::Text) {
        sanitize_cell_value(text)
    } else {
        sanitize_value(text)
    };
    if cell_type == CellType::Percent
        && let Some(points) = parse_number(clean.strip_suffix('%').unwrap_or(&clean))
    {
        return format_ratio(points / 100.0);
    }
    clean
}

/// 切换单元格类型，并做 Percent 的数值换算：
/// - 切到 Percent：现有数字按「百分数」解释（`25` → `0.25`；`25%` → `0.25`）；
/// - 从 Percent 切走：比例还原成百分数（`0.25` → `25`），用户看到的量级不变。
///
/// 返回是否真的改了（Cell Type 面板据此决定要不要保存）。
pub fn set_cell_type(cell: &mut Cell, to: CellType) -> bool {
    let from = cell.cell_type;
    if from == to {
        return false;
    }
    let raw = cell.value.trim().to_string();
    match to {
        CellType::Percent => {
            let ratio = raw
                .strip_suffix('%')
                .and_then(parse_number)
                .map(|points| points / 100.0)
                .or_else(|| parse_number(&raw).map(|points| points / 100.0));
            if let Some(ratio) = ratio {
                cell.value = format_ratio(ratio);
            }
        }
        _ if from == CellType::Percent => {
            if let Some(ratio) = parse_number(&raw) {
                cell.value = format_trim(ratio * 100.0, 2);
            }
        }
        _ => {}
    }
    cell.cell_type = to;
    true
}

/// 比例 → 表格显示文本（`0.25` → `25%`，最多 2 位小数）。
pub fn format_percent_ratio(ratio: f64) -> String {
    format!("{}%", format_trim(ratio * 100.0, 2))
}

/// 比例 → 存储字符串（去掉无意义的尾随 0；最多 6 位，避免浮点尾巴）。
fn format_ratio(ratio: f64) -> String {
    format_trim(ratio, 6)
}

/// 固定最多 `places` 位小数、去掉尾随 0 与 `-0`。
pub fn format_trim(value: f64, places: usize) -> String {
    if !value.is_finite() {
        return String::new();
    }
    let mut text = format!("{value:.places$}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    if text == "-0" { "0".to_string() } else { text }
}

/// 取走已知键之外的所有键（未知键保留，计入体积上限）。
fn extras(obj: &Map<String, Value>, known: &[&str]) -> Map<String, Value> {
    obj.iter()
        .filter(|(k, _)| !known.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// 单元格值：保留用户主动输入的换行（Option/Alt+Enter），制表符折成空格。
/// 外围空白（含首尾换行）去掉，内部空行保留；长度按 Unicode scalar 截到上限。
pub fn sanitize_cell_value(raw: &str) -> String {
    let normalized = raw.replace("\r\n", "\n").replace(['\r', '\t'], " ");
    let mut out = normalized.trim().to_string();
    if out.chars().count() > MAX_CELL_CHARS {
        out = out.chars().take(MAX_CELL_CHARS).collect();
    }
    out
}

/// 单行上下文（TSV 导入/导出、单行提交）：换行/制表符折成空格。
pub fn sanitize_value(raw: &str) -> String {
    sanitize_cell_value(&raw.replace(['\r', '\n'], " "))
}

/// 单元格文本占几行（至少 1）。
pub fn cell_lines(value: &str) -> usize {
    value.split('\n').count().max(1)
}

/// 单元格值对应的内容高度（单行 24px，每多一行 +12px）。
pub fn cell_height(value: &str) -> f64 {
    CELL_H + (cell_lines(value).saturating_sub(1) as f64) * CELL_LINE_H
}

/// 一行的高度 = 该行所有单元格里最高的那个。
pub fn row_height(row: &Row) -> f64 {
    row.cells.iter().map(|c| cell_height(&c.value)).fold(CELL_H, f64::max)
}

/// 列标签：0→A、25→Z、26→AA。
pub fn column_label(index: usize) -> String {
    let mut n = index + 1;
    let mut out = String::new();
    while n > 0 {
        let rem = (n - 1) % 26;
        out.insert(0, (b'A' + rem as u8) as char);
        n = (n - 1) / 26;
    }
    out
}

/// 行标签：1 起。
pub fn row_label(index: usize) -> String {
    (index + 1).to_string()
}

/// 卡宽 = 各列宽之和；ABC/1234 标签在卡片外部，不参与卡宽。
pub fn card_width(table: &Table) -> f64 {
    let cols: f64 = table.columns.iter().map(|c| c.width).sum();
    cols.max(1.0)
}

/// **从原始 `data` 直接算卡宽**（只读 `columns[].width`，不克隆 rows/cells）。
///
/// `CardView` 每张 Table 卡每次 cards 变化都要 width；走 [`from_value`] 会把整张表
/// （最多 100×20 单元格）反序列化一遍。这里按与 `column_from_value` 相同的默认/钳制口径
/// 只求和列宽；列缺失时回落到默认表宽。
pub fn card_width_from_value(data: &Value) -> f64 {
    let cols = data.get("columns").and_then(Value::as_array);
    let widest = data
        .get("rows")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|r| r.get("cells").and_then(Value::as_array).map(Vec::len))
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    let cols_len = cols.map(|a| a.len()).unwrap_or(0);
    if cols_len == 0 && widest == 0 {
        return DEFAULT_TABLE_W;
    }
    let n = cols_len.max(widest).clamp(1, MAX_COLS);
    (0..n)
        .map(|i| {
            cols.and_then(|a| a.get(i))
                .and_then(|col| col.get("width"))
                .and_then(Value::as_f64)
                .filter(|w| w.is_finite() && *w > 0.0)
                .unwrap_or(DEFAULT_COL_W)
                .clamp(20.0, 2000.0)
        })
        .sum::<f64>()
        .max(1.0)
}

/// **把整表列宽按比例缩/放到目标卡宽**（Tidy 用；返回每一列的新 width）。
///
/// 卡宽 = Σ 列宽；Tidy 不能只写 `cards.w`（Table 的 `CardView` 读列宽和）。
/// - 目标必须在 `n*MIN_COL_W ..= n*MAX_COL_W` 内，否则返回 `None`（不猜）。
/// - 每列先按比例 `round` 到 10px、clamp，再把差额从最后一列向前按 10px 分配；
///   分不下去（列数 × 40 已经大于目标）→ `None`。
/// - `columns` 少于行最宽格 → `None`（缺的列没有 width 可写）。
pub fn scale_columns_to_width(data: &Value, target: f64) -> Option<Vec<f64>> {
    if !(target.is_finite() && target > 0.0) {
        return None;
    }
    let cols = data.get("columns")?.as_array()?;
    if cols.is_empty() || cols.len() > MAX_COLS {
        return None;
    }
    let widest = data
        .get("rows")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|r| r.get("cells").and_then(Value::as_array).map(Vec::len))
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    if widest > cols.len() {
        return None;
    }
    let n = cols.len();
    let min = n as f64 * MIN_COL_W;
    let max = n as f64 * MAX_COL_W;
    if target < min - 1e-6 || target > max + 1e-6 {
        return None;
    }
    let widths: Vec<f64> = cols
        .iter()
        .map(|col| {
            col.get("width")
                .and_then(Value::as_f64)
                .filter(|w| w.is_finite() && *w > 0.0)
                .unwrap_or(DEFAULT_COL_W)
                .clamp(MIN_COL_W, MAX_COL_W)
        })
        .collect();
    let cur: f64 = widths.iter().sum();
    if cur <= 0.0 {
        return None;
    }
    let scale = target / cur;
    let mut next: Vec<f64> = widths
        .iter()
        .map(|w| {
            let snapped = ((w * scale) / crate::geometry::GRID).round() * crate::geometry::GRID;
            snapped.clamp(MIN_COL_W, MAX_COL_W)
        })
        .collect();
    let mut diff = target - next.iter().sum::<f64>();
    let step = crate::geometry::GRID;
    let mut i = next.len();
    let mut guard = next.len() * 2000 + 10;
    while diff.abs() > 1e-6 && guard > 0 {
        i = if i == 0 { next.len() - 1 } else { i - 1 };
        if diff > 0.0 && next[i] + step <= MAX_COL_W + 1e-6 {
            next[i] += step;
            diff -= step;
        } else if diff < 0.0 && next[i] - step >= MIN_COL_W - 1e-6 {
            next[i] -= step;
            diff += step;
        }
        guard -= 1;
    }
    (diff.abs() <= 1e-6).then_some(next)
}

/// 判断整表是否满足写入约束。`Err` 是给服务端/客户端的可读原因，不静默改数据。
pub fn validate(table: &Table) -> Result<(), String> {
    if table.title.chars().count() > MAX_TITLE_CHARS {
        return Err(format!("the table title is longer than {MAX_TITLE_CHARS} characters"));
    }
    if table.rows.is_empty() || table.rows.len() > MAX_ROWS {
        return Err(format!("a table needs 1..={MAX_ROWS} rows"));
    }
    if table.columns.is_empty() || table.columns.len() > MAX_COLS {
        return Err(format!("a table needs 1..={MAX_COLS} columns"));
    }
    for row in &table.rows {
        if row.cells.len() != table.columns.len() {
            return Err("every row must have exactly one cell per column".to_string());
        }
        for cell in &row.cells {
            if cell.value.chars().count() > MAX_CELL_CHARS {
                return Err(format!("a cell is longer than {MAX_CELL_CHARS} characters"));
            }
        }
    }
    let bytes = serde_json::to_vec(&to_value(table))
        .map_err(|e| format!("could not measure the table: {e}"))?
        .len();
    if bytes > MAX_DATA_BYTES {
        return Err(format!("the table is over {MAX_DATA_BYTES} bytes"));
    }
    Ok(())
}

/// 插入一行（空单元格，白底）；到上限则不改。
pub fn insert_row(table: &mut Table, at: usize) -> bool {
    if table.rows.len() >= MAX_ROWS {
        return false;
    }
    let at = at.min(table.rows.len());
    table.rows.insert(
        at,
        Row {
            cells: vec![Cell::default(); table.columns.len()],
            extra: Map::new(),
        },
    );
    true
}

/// 删除一行；只剩 1 行时不动。
pub fn delete_row(table: &mut Table, at: usize) -> bool {
    if table.rows.len() <= 1 || at >= table.rows.len() {
        return false;
    }
    table.rows.remove(at);
    true
}

/// 插入一列（默认宽 100、白格）；到上限则不改。
pub fn insert_column(table: &mut Table, at: usize) -> bool {
    if table.columns.len() >= MAX_COLS {
        return false;
    }
    let at = at.min(table.columns.len());
    table.columns.insert(at, Column::default());
    // 新列的第 1 行与首行同色（默认 gray）；其余新格保持白色。
    let header_color = table
        .rows
        .first()
        .and_then(|row| row.cells.first())
        .and_then(|cell| cell.color.clone());
    for (index, row) in table.rows.iter_mut().enumerate() {
        let mut cell = Cell::default();
        if index == 0 {
            cell.color = header_color.clone();
        }
        row.cells.insert(at, cell);
    }
    true
}

/// 删除一列；只剩 1 列时不动。
pub fn delete_column(table: &mut Table, at: usize) -> bool {
    if table.columns.len() <= 1 || at >= table.columns.len() {
        return false;
    }
    table.columns.remove(at);
    for row in &mut table.rows {
        if at < row.cells.len() {
            row.cells.remove(at);
        }
    }
    true
}

/// 移动行：`from` → `to`（`to` 是删除后插入的下标）；越界/相同则不动。
pub fn move_row(table: &mut Table, from: usize, to: usize) -> bool {
    if from >= table.rows.len() || to >= table.rows.len() || from == to {
        return false;
    }
    let row = table.rows.remove(from);
    table.rows.insert(to, row);
    true
}

/// 移动列：`from` → `to`（列宽与每行单元格一起走）。
pub fn move_column(table: &mut Table, from: usize, to: usize) -> bool {
    if from >= table.columns.len() || to >= table.columns.len() || from == to {
        return false;
    }
    let col = table.columns.remove(from);
    table.columns.insert(to, col);
    for row in &mut table.rows {
        if from < row.cells.len() && to < row.cells.len() {
            let cell = row.cells.remove(from);
            row.cells.insert(to, cell);
        }
    }
    true
}

/// 整表 CSV（含首行；RFC 4180）。
///
/// - 值取**存储值**（与 TSV 同一口径）：百分比是 `0.25`、日期是原字符串，不带显示格式；
/// - 字段含 `,` / `"` / CR / LF 时用双引号包住，内部的 `"` 翻倍；
/// - 行间用 **CRLF**（Excel 友好），最后一行不带换行；
/// - **不带 BOM**：BOM 是下载层的编码约定（Windows Excel 需要），纯函数只产出文本。
pub fn to_csv(table: &Table) -> String {
    table
        .rows
        .iter()
        .map(|row| {
            row.cells
                .iter()
                .map(|c| csv_field(&c.value))
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect::<Vec<_>>()
        .join("\r\n")
}

/// CSV 字段转义：只在必要时加引号（RFC 4180）。
fn csv_field(raw: &str) -> String {
    if raw.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", raw.replace('"', "\"\""))
    } else {
        raw.to_string()
    }
}

/// 整表 TSV（不含行列标签）。换行在 TSV 里没有表示，导出时折成空格。
pub fn to_tsv(table: &Table) -> String {
    table
        .rows
        .iter()
        .map(|row| {
            row.cells
                .iter()
                .map(|c| sanitize_value(&c.value))
                .collect::<Vec<_>>()
                .join("\t")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 解析外部 TSV：空文本 = 无内容；行尾换行忽略；每行按 Tab 切。
pub fn parse_tsv(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.split('\t').map(sanitize_value).collect())
        .collect()
}

/// 把 TSV 矩形块写进表（从 `(row,col)` 开始），按需扩表；返回是否改动。
///
/// 超出上限的部分裁掉，不扩到上限之外。单格样式保持原值，只改 `value`。
pub fn paste_tsv(table: &mut Table, row: usize, col: usize, block: &[Vec<String>]) -> bool {
    if block.is_empty() || row >= table.rows.len() || col >= table.columns.len() {
        return false;
    }
    let need_rows = (row + block.len()).min(MAX_ROWS);
    let widest = block.iter().map(Vec::len).max().unwrap_or(0);
    let need_cols = (col + widest).min(MAX_COLS);
    while table.rows.len() < need_rows {
        insert_row(table, table.rows.len());
    }
    while table.columns.len() < need_cols {
        insert_column(table, table.columns.len());
    }
    let mut changed = false;
    for (dr, line) in block.iter().enumerate() {
        let r = row + dr;
        if r >= table.rows.len() {
            break;
        }
        for (dc, value) in line.iter().enumerate() {
            let c = col + dc;
            if c >= table.columns.len() {
                break;
            }
            let next = sanitize_value(value);
            if table.rows[r].cells[c].value != next {
                table.rows[r].cells[c].value = next;
                changed = true;
            }
        }
    }
    changed
}

/// 单元格背景色 class：token 走卡片色表，自定义 hex 走 inline style（调用方另拼 `custom_bg_style`）。
pub fn cell_is_dark(cell: &Cell) -> bool {
    crate::palette::is_dark_card(&cell.color)
}

#[cfg(test)]
mod tests;
