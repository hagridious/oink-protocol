//! `oink.view/1` 只读快照的 wire 记录；字段名、camelCase 与缺省值就是外部 JSON 形状（只加键、不改名、不改形状）。

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{CardKind, GroupMemberKind};

fn default_true() -> bool {
    true
}

fn text_field(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_string)
}

/// 组内成员引用：`kind` + 容器 ref（JSON 键就是 `id`）+ 列号，顺序 = 数组位置。
/// 与 [`super::GroupMember`] 同形，但按外部容器容错（缺 `id` → 空串），两者不合并。
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MemberRecord {
    pub kind: GroupMemberKind,
    pub id: String,
    pub col: usize,
}

impl MemberRecord {
    /// 容错读取容器里的一个成员对象；kind 认不出 → `None`。
    pub fn from_json(v: &Value) -> Option<Self> {
        let kind = v
            .get("kind")
            .and_then(Value::as_str)
            .and_then(GroupMemberKind::from_name)?;
        Some(Self {
            kind,
            id: text_field(v, "id").unwrap_or_default(),
            col: v.get("col").and_then(Value::as_u64).unwrap_or(0) as usize,
        })
    }
}

impl<'de> Deserialize<'de> for MemberRecord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        Self::from_json(&value).ok_or_else(|| serde::de::Error::custom("unknown group member kind"))
    }
}

/// 快照 `board`（以及 `boards[]` 里的合成画板行）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ViewBoardRecord {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub parent_id: Option<String>,
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub w: Option<f64>,
    #[serde(default)]
    pub deleted_at: Option<i64>,
    pub sort_order: i64,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub pinned_at: Option<i64>,
    #[serde(default)]
    pub dock_order: Option<i64>,
    #[serde(default)]
    pub z: f64,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub canvas_bg: Option<String>,
    #[serde(default = "default_true")]
    pub show_dot_grid: bool,
    #[serde(default)]
    pub grid_style: Option<String>,
    #[serde(default)]
    pub canvas_zoom: Option<f64>,
    #[serde(default)]
    pub canvas_pan_x: Option<f64>,
    #[serde(default)]
    pub canvas_pan_y: Option<f64>,
    #[serde(default)]
    pub card_count: Option<i64>,
}

/// 快照 `cards[]`（只含根板的卡；`image` / `file` 的 `data.assetId` 仍是本机 id）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ViewCardRecord {
    pub id: String,
    pub board_id: String,
    pub kind: CardKind,
    pub x: f64,
    pub y: f64,
    pub w: Option<f64>,
    pub h: Option<f64>,
    pub color: Option<String>,
    pub z_index: i64,
    pub data: Value,
    #[serde(default)]
    pub deleted_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// 快照 `groups[]`（根板分组，成员已改写成快照命名空间）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ViewGroupRecord {
    pub id: String,
    pub board_id: String,
    pub title: String,
    pub x: f64,
    pub y: f64,
    pub w: Option<f64>,
    /// 组根实测高（DOM px；`placements.h`，缺省 None）。
    pub h: Option<f64>,
    pub z: f64,
    pub color: Option<String>,
    pub collapsed: bool,
    pub show_title: bool,
    pub locked: bool,
    pub deleted_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(default)]
    pub members: Vec<MemberRecord>,
}
