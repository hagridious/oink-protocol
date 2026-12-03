//! Group 容器实体（schema v11）：**不是 card**，成员关系在 `group_members`。
//!
//! 纯数据与纯逻辑住在这里：wire 形状、成员判别式、列归一化。持久化在
//! `server::db::groups`，写核心在 `server::agent::ops`，交互在 `store` / `groups` 组件。

use serde::{Deserialize, Serialize};

/// 组内成员类型。`Group` 是给未来嵌套留的门；v1 的写核心只接受 `Card` / `Board`。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum GroupMemberKind {
    Card,
    Board,
    Group,
}

impl GroupMemberKind {
    pub const ALL: [Self; 3] = [Self::Card, Self::Board, Self::Group];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::Board => "board",
            Self::Group => "group",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "card" => Some(Self::Card),
            "board" => Some(Self::Board),
            "group" => Some(Self::Group),
            _ => None,
        }
    }

    /// v1 只允许写入这两种；`Group` 在 schema 里开门，但“组里套组”的 UI/递归语义未实现。
    pub fn is_writable(self) -> bool {
        matches!(self, Self::Card | Self::Board)
    }
}

/// 一条成员引用：`kind` + 裸 id + 列号。顺序由数组位置决定（= `group_members.seq`）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GroupMember {
    pub kind: GroupMemberKind,
    pub id: String,
    #[serde(default)]
    pub col: usize,
}

/// 画布上的 group 容器。字段与 `groups` 表一一对应；`members` 由关系表读出后内联。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: String,
    pub board_id: String,
    pub title: String,
    pub x: f64,
    pub y: f64,
    pub w: Option<f64>,
    pub z: f64,
    pub color: Option<String>,
    pub collapsed: bool,
    pub show_title: bool,
    pub locked: bool,
    pub deleted_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(default)]
    pub members: Vec<GroupMember>,
}

impl Group {
    pub fn card_members(&self) -> impl Iterator<Item = &str> {
        self.members
            .iter()
            .filter(|m| m.kind == GroupMemberKind::Card)
            .map(|m| m.id.as_str())
    }

    pub fn board_members(&self) -> impl Iterator<Item = &str> {
        self.members
            .iter()
            .filter(|m| m.kind == GroupMemberKind::Board)
            .map(|m| m.id.as_str())
    }

    /// 当前列数（至少 1）。用于组宽折算与落点判定。
    pub fn column_count(&self) -> usize {
        self.members.iter().map(|m| m.col).max().map_or(1, |m| m + 1)
    }
}

/// v1 最多 2 列。与旧 `types::group::MAX_GROUP_COLS` 同名会冲突（旧模块在
/// `pub use group::*` 里），所以这里用独立名字；旧模块删除后再统一。
pub const GROUP_COL_LIMIT: usize = 2;

/// 组内最多列数（与 [`GROUP_COL_LIMIT`] 同值；旧调用点保留这个名字）。
pub const MAX_GROUP_COLS: usize = GROUP_COL_LIMIT;

/// 成员区左右内边距（world px）= `.group-body` 的 `p-5`（20px）。
pub const GROUP_BODY_PAD_X: f64 = 20.0;
/// 列距（world px）= `.group-rows` 的 `gap-x-5`（20px）。
pub const GROUP_LANE_GAP: f64 = 20.0;

/// 换列后按「列宽不变」折算组宽（结果取整到 10px 网格）。
pub fn group_width_for_cols(w: f64, n: usize, next_n: usize) -> f64 {
    let n = n.max(1) as f64;
    let next_n = next_n.max(1) as f64;
    if (n - next_n).abs() < f64::EPSILON {
        return w;
    }
    let lane = ((w - 2.0 * GROUP_BODY_PAD_X - (n - 1.0) * GROUP_LANE_GAP) / n).max(1.0);
    let next = next_n * lane + (next_n - 1.0) * GROUP_LANE_GAP + 2.0 * GROUP_BODY_PAD_X;
    (next / 10.0).round() * 10.0
}

/// 成员数组归一化：去空 id、按 `(kind, id)` 去重、列号压成从 0 开始的连续列、最多 2 列。
///
/// **不改变数组顺序**（顺序 = `seq`）；只改 `col`。返回是否有改动。
pub fn normalize_members(members: &mut Vec<GroupMember>) -> bool {
    let before = members.clone();
    members.retain(|m| !m.id.is_empty());
    let mut seen = std::collections::HashSet::new();
    members.retain(|m| seen.insert((m.kind, m.id.clone())));

    // 收集出现过的列号，按升序映射到 0..n；超过上限的并进最后一列。
    let mut used: Vec<usize> = members.iter().map(|m| m.col).collect();
    used.sort_unstable();
    used.dedup();
    if used.len() > GROUP_COL_LIMIT {
        used.truncate(GROUP_COL_LIMIT);
    }
    let map = |col: usize| -> usize { used.iter().position(|c| *c == col).unwrap_or(GROUP_COL_LIMIT - 1) };
    for m in members.iter_mut() {
        m.col = map(m.col);
    }

    *members != before
}

/// 所有组收走的**卡片**成员 id（画布据此过滤成员卡）。
pub fn group_card_member_set(groups: &[Group]) -> std::collections::HashSet<String> {
    groups
        .iter()
        .flat_map(|g| g.members.iter())
        .filter(|m| m.kind == GroupMemberKind::Card)
        .map(|m| m.id.clone())
        .collect()
}

/// 所有组收走的**画板**成员 id（画布据此过滤子画板图标）。
pub fn group_board_member_set(groups: &[Group]) -> std::collections::HashSet<String> {
    groups
        .iter()
        .flat_map(|g| g.members.iter())
        .filter(|m| m.kind == GroupMemberKind::Board)
        .map(|m| m.id.clone())
        .collect()
}

/// 某张卡片属于哪个组（唯一归属；找不到 → None）。
pub fn group_owner_of_entity(groups: &[Group], card_id: &str) -> Option<String> {
    groups
        .iter()
        .find(|g| {
            g.members
                .iter()
                .any(|m| m.kind == GroupMemberKind::Card && m.id == card_id)
        })
        .map(|g| g.id.clone())
}
