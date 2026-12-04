//! 批注类型与上限（features/42）。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const ANNOTATION_BODY_MAX: usize = 4000;

pub const ANNOTATION_SOURCE_USER: &str = "user";
pub const ANNOTATION_SOURCE_AGENT: &str = "agent";

/// 旧批注目标的 wire 名；库里现存行仍用它，读侧按目标列归一。
pub const ANNOTATION_TARGET_CARD: &str = "card";
/// 通用条目目标。
pub const ANNOTATION_TARGET_ITEM: &str = "item";
/// 集合目标（板级计数针对集合）。
pub const ANNOTATION_TARGET_COLLECTION: &str = "collection";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Annotation {
    pub id: String,
    pub target_kind: String,
    pub target_id: String,
    pub contact_id: String,
    pub body: String,
    pub spoken_at: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub source: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AnnotationInput {
    #[serde(default)]
    pub contact_id: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub spoken_at: Option<i64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AnnotationCounts {
    pub counts: BTreeMap<String, u32>,
    pub total: u32,
}
