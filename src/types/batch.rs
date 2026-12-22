//! 通用 batch/patch wire：对 `Item` / `Placement` / `Collection` 的有序局部改，单事务落库。
//!
//! 这是内核的写原语，不是画布的 `Op` 投影：没有 `cardId` / `boardId` / 分组语义。
//! 每个 patch 的 `data` 都是 RFC 7386 顶层 Merge Patch（`null` = 删键）；集合几何走
//! `PlacementPatch`，不混进 `CollectionPatch`。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::store::{CreateCollection, CreateItem, CreatePlacement};

/// 一批 patch 的硬上限（内核强制；超了整批拒绝，不做部分应用）。
pub const MAX_BATCH_OPS: usize = 100;

/// 一次通用批写。按 `ops` 顺序在**一个事务**里应用；任一 patch 失败则整批回滚。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreBatch {
    #[serde(default)]
    pub ops: Vec<BatchOp>,
}

impl StoreBatch {
    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }
}

/// 一条 patch。`create_*` 是严格新建（id 撞了失败），`update_*` 只改给出的字段，
/// `delete_*` 是软删（进回收站）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", content = "value", rename_all = "snake_case")]
pub enum BatchOp {
    CreateItem(CreateItem),
    /// 让条目存在且可见：没有就建，有（含软删）就置成这份字段并清 `deleted_at`。
    UpsertItem(CreateItem),
    UpdateItem {
        id: String,
        patch: ItemPatch,
    },
    DeleteItem {
        id: String,
    },
    /// 硬删条目及其放置、批注目标（不可恢复）。
    PurgeItem {
        id: String,
    },
    CreatePlacement(CreatePlacement),
    /// 让放置存在且可见：没有就建，有（含软删）就置成这份字段并清 `deleted_at`。
    UpsertPlacement(CreatePlacement),
    UpdatePlacement {
        id: String,
        patch: PlacementPatch,
    },
    DeletePlacement {
        id: String,
    },
    CreateCollection(CreateCollection),
    UpdateCollection {
        id: String,
        patch: CollectionPatch,
    },
    DeleteCollection {
        id: String,
    },
    /// 硬删集合子树及其放置、条目、批注目标（不可恢复）。
    PurgeCollection {
        id: String,
    },
}

/// 条目局部改：batch 入口的 `data` 与当前 `items.data` 做顶层 Merge Patch；
/// 作为 `UpdateItem` 用于单条 `PATCH /api/items/{id}` 时 `data` 整体替换。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

impl ItemPatch {
    pub fn is_empty(&self) -> bool {
        self.kind.is_none()
            && self.title.is_none()
            && self.data.is_none()
            && self.search_text.is_none()
            && self.archived.is_none()
    }
}

/// 放置局部改：batch 入口的 `data` 与当前 `placements.data` 做顶层 Merge Patch；
/// 作为 `UpdatePlacement` 用于单条 `PATCH /api/placements/{id}` 时 `data` 整体替换。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacementPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::serde_util::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub view_id: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::serde_util::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub parent_id: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(
        default,
        deserialize_with = "crate::serde_util::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub w: Option<Option<f64>>,
    #[serde(
        default,
        deserialize_with = "crate::serde_util::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub h: Option<Option<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub z: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl PlacementPatch {
    pub fn is_empty(&self) -> bool {
        self.collection_id.is_none()
            && self.view_id.is_none()
            && self.parent_id.is_none()
            && self.x.is_none()
            && self.y.is_none()
            && self.w.is_none()
            && self.h.is_none()
            && self.z.is_none()
            && self.sort_order.is_none()
            && self.data.is_none()
    }
}

/// 集合局部改；`data` 与当前 `collections.data` 做顶层 Merge Patch（单条 PATCH 与 batch 同口径）。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::serde_util::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub parent_id: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
}

impl CollectionPatch {
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.parent_id.is_none()
            && self.kind.is_none()
            && self.data.is_none()
            && self.sort_order.is_none()
    }
}

/// 批写结果：只给 id 与每个被触及集合的新 `rev`（完整行由调用方按需再读）。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchResult {
    pub created_items: Vec<String>,
    pub changed_items: Vec<String>,
    pub created_placements: Vec<String>,
    pub changed_placements: Vec<String>,
    pub created_collections: Vec<String>,
    pub changed_collections: Vec<String>,
    /// 本批 bump 过 `data.rev` 的集合（已删集合不在其中）。
    pub touched_collections: Vec<String>,
    /// 每个 touched 集合的新 `rev`。
    pub revs: BTreeMap<String, i64>,
}

#[cfg(test)]
#[path = "batch_tests.rs"]
mod tests;
