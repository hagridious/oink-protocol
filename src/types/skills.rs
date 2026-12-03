//! 设置页「Skills」的 wire 形状（机制见 `docs/features/40-agent-skills.md`）。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SkillView {
    pub id: String,
    pub name: String,
    pub description: String,

    pub source: String,
    pub enabled: bool,
    pub digest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SkillsView {
    /// `<data-dir>/skills/` 的绝对路径：设置页要让用户知道往哪拷。
    pub path: String,
    pub skills: Vec<SkillView>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SkillUpdateBody {
    pub enabled: bool,
}
