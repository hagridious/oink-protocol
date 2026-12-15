//! 组内成员类型 [`GroupMemberKind`]（schema v11）。
//!
//! **为什么还住在 protocol**：core 的共享容器格式（`.oink` / `oink.view/1` 的 format record）与
//! REST 行都用它当字段类型，属于**冻结的外部格式**；`Group` / `GroupMember` 是画布视图模型，
//! 已搬到 `oink-canvas`（`oink-canvas/ui/src/types/groups.rs`）。

use serde::{Deserialize, Serialize};

/// 组内成员类型。`Group` 是给未来嵌套留的门；v1 的写核心只接受 `Card` / `Board`。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum GroupMemberKind {
    Card,
    Board,
    Group,
}

/// 一条成员引用：`kind` + 裸 id + 列号。顺序由数组位置决定。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GroupMember {
    pub kind: GroupMemberKind,
    pub id: String,
    #[serde(default)]
    pub col: usize,
}

impl GroupMember {
    /// 成员放置行的 id 约定（画板成员 `placement_board_<集合 id>`，条目成员 `placement_<条目 id>`）。
    pub fn placement_id(&self) -> String {
        match self.kind {
            GroupMemberKind::Board => format!("placement_board_{}", self.id),
            GroupMemberKind::Card | GroupMemberKind::Group => format!("placement_{}", self.id),
        }
    }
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
