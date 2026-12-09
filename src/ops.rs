//! **ops 的跨端 wire 与共享算术**：`Op` / 补丁 DTO、硬上限、落点网格、复制偏移与 FNV-1a 指纹。
//!
//! core（写核心、agent、MCP）与 canvas（差异算法）都 serde 这里的同一份类型；差异算法
//! （`diff_ops` / `rebase_cards`）依赖画布视图模型，仍住 `oink-canvas`。改字段只改这里，
//! 两端不会出现"看起来一样、实际各写一份"的 wire 漂移。

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::types::{CardKind, GroupMember};

/// 一批 op 的硬上限（服务端强制）。客户端按它切段，超了整批拒绝（`TOO_MANY_OPS`）。
pub const MAX_OPS: usize = 100;

/// 落点吸附的网格步长（世界坐标 px）：前端拖拽 / 粘贴 / 方向键与服务端 agent 落点共用。
pub const GRID: f64 = 10.0;

/// 复制/粘贴副本的落点偏移（世界 px）：两个网格，保证副本仍在 10px 网格上。
pub const COPY_OFFSET: f64 = GRID * 2.0;

/// FNV-1a 64 位（纯函数、无依赖；服务端用它算 `/ops` 的幂等指纹）。
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// 一条 op 的 wire 形状：`{"op":"create", …}` / `{"op":"update", …}`。
///
/// 客户端只发 `restore/update/trash/delete` 与 `group_*`；`create` 是 agent 的严格新建
/// （撞 id 回 409，绝不复活软删行）。服务端在一个事务里应用一整批。
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    /// 建一张卡；`id` 省略则服务端生成，`x`/`y` 必填（世界坐标，服务端吸附到 10px 网格）。
    Create {
        #[serde(default)]
        id: Option<String>,
        kind: CardKind,
        x: f64,
        y: f64,
        #[serde(default)]
        w: Option<f64>,
        #[serde(default)]
        color: Option<String>,
        #[serde(default, rename = "zIndex")]
        z_index: Option<i64>,
        #[serde(default)]
        data: Value,
    },
    /// 让条目存在且可见：库里没有就建；已存在（含回收站）就置成这份字段。
    Restore {
        id: String,
        kind: CardKind,
        x: f64,
        y: f64,
        #[serde(default)]
        w: Option<f64>,
        #[serde(default)]
        color: Option<String>,
        #[serde(default, rename = "zIndex")]
        z_index: Option<i64>,
        #[serde(default)]
        data: Value,
    },
    /// 改一张卡；`data` 给整体替换（`dataMerge` 走 top-level merge patch）。
    Update {
        #[serde(rename = "cardId")]
        card_id: String,
        patch: CardPatch,
    },
    /// 软删（进回收站，可恢复）。
    Trash {
        #[serde(rename = "cardId")]
        card_id: String,
    },
    /// 硬删（不可恢复；只由"撤销一次新建/粘贴"显式点名）。
    Delete {
        #[serde(rename = "cardId")]
        card_id: String,
    },
    /// 新建分组容器；`members` 可空。
    GroupCreate {
        #[serde(default, rename = "groupId")]
        group_id: Option<String>,
        x: f64,
        y: f64,
        #[serde(default)]
        w: Option<f64>,
        #[serde(default)]
        z: Option<f64>,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        color: Option<String>,
        #[serde(default)]
        collapsed: Option<bool>,
        #[serde(default, rename = "showTitle")]
        show_title: Option<bool>,
        #[serde(default)]
        locked: Option<bool>,
        #[serde(default)]
        members: Vec<GroupMember>,
    },
    /// 改一个分组：几何/呈现可选，`members` 给了就整体替换（顺序 = `seq`）。
    GroupUpdate {
        #[serde(rename = "groupId")]
        group_id: String,
        patch: GroupPatch,
    },
    /// 整组软删：组 + 成员一起进回收站。
    GroupTrash {
        #[serde(rename = "groupId")]
        group_id: String,
    },
    /// 硬删整组；只由"撤销一次新建 group"显式点名。
    GroupDelete {
        #[serde(rename = "groupId")]
        group_id: String,
    },
}

impl Op {
    /// 这条 op 触及的条目 id（`Create` 例外：新 id 由写核心生成）。
    pub fn changed_card_id(&self) -> Option<&str> {
        match self {
            Op::Update { card_id, .. } | Op::Trash { card_id } | Op::Delete { card_id } => Some(card_id),
            Op::Restore { id, .. } => Some(id),
            Op::Create { .. }
            | Op::GroupCreate { .. }
            | Op::GroupUpdate { .. }
            | Op::GroupTrash { .. }
            | Op::GroupDelete { .. } => None,
        }
    }

    /// 这条 op 触及的分组 id（`GroupCreate` 例外：新 id 由写核心生成）。
    pub fn changed_group_id(&self) -> Option<&str> {
        match self {
            Op::GroupUpdate { group_id, .. } | Op::GroupTrash { group_id } | Op::GroupDelete { group_id } => {
                Some(group_id)
            }
            Op::Create { .. }
            | Op::Restore { .. }
            | Op::Update { .. }
            | Op::Trash { .. }
            | Op::Delete { .. }
            | Op::GroupCreate { .. } => None,
        }
    }
}

/// 条目局部改：只写给出的字段。
///
/// `Option<Option<T>>` + [`double_option`] 才能区分"字段缺失"与"显式 null"；`data` 是整体替换，
/// `data_merge` 是 RFC 7386 顶层合并，两者互斥。
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<f64>,
    /// 实测高度；`null` = 清空。
    #[serde(default, deserialize_with = "double_option", skip_serializing_if = "Option::is_none")]
    pub h: Option<Option<f64>>,
    #[serde(default, deserialize_with = "double_option", skip_serializing_if = "Option::is_none")]
    pub color: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub z_index: Option<i64>,
    /// 换集合（跨板移动）；省略 = 不动。
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "boardId")]
    pub board_id: Option<String>,
    /// 与当前 `data` 做顶层 Merge Patch（`null` = 删键）；与 `data` 互斥。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_merge: Option<Value>,
}

impl CardPatch {
    /// 这个补丁有没有实际内容（空补丁不该发出去，也不该无谓地 bump `rev`）。
    pub fn is_empty(&self) -> bool {
        self.data.is_none()
            && self.x.is_none()
            && self.y.is_none()
            && self.w.is_none()
            && self.h.is_none()
            && self.color.is_none()
            && self.z_index.is_none()
            && self.board_id.is_none()
            && self.data_merge.is_none()
    }
}

/// 分组局部改：只写给出的字段；`members` 给了就整体替换。
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub z: Option<f64>,
    #[serde(default, deserialize_with = "double_option", skip_serializing_if = "Option::is_none")]
    pub w: Option<Option<f64>>,
    #[serde(default, deserialize_with = "double_option", skip_serializing_if = "Option::is_none")]
    pub color: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collapsed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "showTitle")]
    pub show_title: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "boardId")]
    pub board_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<GroupMember>>,
}

/// 有值 → `Some(Some(v))`；显式 `null` → `Some(None)`；缺字段 → `None`。
pub(crate) fn double_option<'de, D, T>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

#[cfg(test)]
mod tests;
