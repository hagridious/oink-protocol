//! **插件那一栏的界面视图类型**（wire 形状见 `oink-core/src/server/capabilities/plugins/view.rs`，契约 `docs/contract/api/`）。
//!
//! 与 `types/chat.rs` 同一个口径：从 `types.rs` 拆出来（约束 18），`pub use` 保持旧路径可用。
//!
//! **这里不出现任何文案**：`id` / `kind` / `missing.kind` 都是机器可路由的标签，
//! 界面按它们取词（`docs/contract/ui/wording.md`：界面文案的唯一来源是 `locales/`）。

use serde::{Deserialize, Serialize};

/// 「联网搜索」的能力 id（**wire 契约**：与后端的 `oink-core/src/server/capabilities/plugins/types.rs` 的 `WEB_SEARCH_ID`、`llm.json` 的档位同源）。
///
/// 前端需要它一次：Plugins 那一栏要认出"哪张卡有可调参数"（`docs/notes/web-search.md §3` 的透传档）。
/// 常量只住在这里，别处写字符串字面量就会漂。
pub const WEB_SEARCH_CAPABILITY_ID: &str = "web-search";

/// `GET /api/plugins` 的响应：编译进来的全部能力与它们此刻的状态。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PluginsView {
    pub capabilities: Vec<CapabilityView>,
}

/// 一个能力此刻的状态。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityView {
    /// 稳定 id（界面按它取词、也用它拼 `PUT` 的路径）。
    pub id: String,
    /// 分类（现在只有 `official`）。
    #[serde(default)]
    pub kind: String,
    /// 用户开着它吗。
    pub enabled: bool,
    /// 开着但用不了的理由（`None` = 可用或已关闭）。
    #[serde(default)]
    pub missing: Option<MissingView>,
    /// 它贡献的工具名（设置页显示"它给了什么"）。
    #[serde(default)]
    pub tools: Vec<String>,
    /// 它自己的配置文件（`None` = 没有自己的配置文件）。
    #[serde(default)]
    pub config_file: Option<String>,
}

/// **缺什么**（`features/28` §3 的"需要配置"那一档）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MissingView {
    /// 能力开着，但它依赖的权限组被关了（`group` = 组的界面名，英文）。
    NeedsPermission { group: String },
    /// 能力开着，但配置不全（`reason` 是**给日志/开发看的英文短句**，不是界面文案）。
    NeedsConfig { reason: String },
}

/// `PUT /api/plugins/{id}` 的请求体（局部更新：给出的字段才改）。
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct PluginUpdate {
    /// 只有"改开关"时才给。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 只有"改配置"时才给（整份替换那个能力的配置文件）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<serde_json::Value>,
}

impl PluginUpdate {
    /// 只改开关。
    pub fn enabled(enabled: bool) -> Self {
        Self {
            enabled: Some(enabled),
            config: None,
        }
    }
}
