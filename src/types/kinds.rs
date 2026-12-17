//! 卡片 kind（内置 + 有界驻留的扩展 kind）与扩展卡 `data` 信封的形状校验。
//!
//! `CardKind::ALL` / 名称映射是跨端唯一清单；扩展 kind 的形状与 `data` 信封以 `oink.ext/1` 规范为准。

use serde::{Deserialize, Serialize};

impl CardKind {
    /// **URL 类卡**：只有 `link`，`data.url` 就是"这张卡指向哪里"。
    pub fn is_url_card(self) -> bool {
        self == CardKind::Link
    }

    /// 只有这两种 kind 的 `data.assetId` 指向 `assets/` 里的真实文件（读它的是画布的 `card_asset_id`）。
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
    /// **扩展卡**：`ext:<扩展 id>:<卡片类型 id>`。字符串有界驻留，`CardKind` 保持 `Copy`；
    /// 写入路径由 [`ext_kind_parts`] 限形，读库用 [`CardKind::from_db`] 保留坏值（超限归一为 [`INVALID_KIND`]）。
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
    /// 读库/反序列化用 [`CardKind::from_db`]（保留坏值；超限归一见 [`INVALID_KIND`]）。不叫 `from_str`：避免 `should_implement_trait`。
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

    /// **读库/反序列化用**：内置 kind 原样，其它字符串保留成 [`CardKind::Ext`]（不降级成 note）；
    /// 只有超过驻留长度/池上限的值归一为 [`INVALID_KIND`]，避免任意字符串在进程内无限驻留。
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
    /// 关掉（hover 仍生效，由 `oink-canvas/ui/src/cards/mod.rs` 的 `GroupMemberScope` 传给 `TableCard`；侧栏 Table 工具也随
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

/// 坏 kind 的溢出归一值；驻留池满时合法扩展 kind 也会落到这里。
pub const INVALID_KIND: &str = "invalid";

/// 驻留上限：每条 ≤128 字节、最多 2048 条，使坏 kind 的内存占用有界。
const MAX_INTERNED_KINDS: usize = 2048;
pub(super) const MAX_INTERNED_KIND_LEN: usize = 128;

fn intern_kind(raw: &str) -> &'static str {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};

    if raw.len() > MAX_INTERNED_KIND_LEN {
        return INVALID_KIND;
    }
    static KINDS: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut kinds = KINDS
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(&known) = kinds.get(raw) {
        return known;
    }
    if kinds.len() >= MAX_INTERNED_KINDS {
        return INVALID_KIND;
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
