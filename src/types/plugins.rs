//! 插件能力视图与开关写入（`GET /api/plugins`、`PUT /api/plugins/{id}`），`/api/plugins` wire 的唯一形状。
//! v1 能力没有自己的配置文件，`PUT` 只收 `enabled`；未知顶层字段（含 `config`、`enable`）一律 400。

use serde::{Deserialize, Serialize};

/// 「联网搜索」的能力 id（与 core 的 `WEB_SEARCH_ID`、`llm.json` 的档位同源）。
pub const WEB_SEARCH_CAPABILITY_ID: &str = "web-search";

/// 随二进制编译进来的插件。
pub const CAPABILITY_KIND_OFFICIAL: &str = "official";
/// 内建能力（如画布操作），不出现在 Plugins 页。
pub const CAPABILITY_KIND_BUILT_IN: &str = "built-in";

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
    /// 稳定 id（界面取词、拼 `PUT` 路径都用它）。
    pub id: String,
    /// `official` / `built-in`。
    #[serde(default)]
    pub kind: String,
    pub enabled: bool,
    /// 开着但用不了的理由（`None` = 可用或已关闭）。
    #[serde(default)]
    pub missing: Option<MissingView>,
    /// 它贡献的工具名（设置页显示它给了什么）。
    #[serde(default)]
    pub tools: Vec<String>,
}

/// 缺什么（「需要配置」那一档）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MissingView {
    /// 能力开着，但它依赖的权限组被关了（`group` = 组的界面名，英文）。
    NeedsPermission { group: String },
    /// 能力开着，但配置不全（`reason` 是给日志/开发看的英文短句，不是界面文案）。
    NeedsConfig { reason: String },
}

/// `PUT /api/plugins/{id}` 的请求体：只写开关；未知字段一律拒。`enabled` 缺省或 `null` = 不改。
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PluginUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl PluginUpdate {
    /// 只改开关。
    pub fn enabled(enabled: bool) -> Self {
        Self { enabled: Some(enabled) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_view_round_trips_without_config_file() {
        let value = serde_json::json!({
            "id": "web-search",
            "kind": CAPABILITY_KIND_OFFICIAL,
            "enabled": true,
            "missing": null,
            "tools": ["web_search"],
        });
        let view: CapabilityView = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(view.kind, CAPABILITY_KIND_OFFICIAL);
        assert_eq!(serde_json::to_value(&view).unwrap(), value);
    }

    #[test]
    fn plugin_update_accepts_only_enabled() {
        assert_eq!(
            serde_json::from_str::<PluginUpdate>(r#"{"enabled":false}"#)
                .unwrap()
                .enabled,
            Some(false)
        );
        assert_eq!(
            serde_json::from_str::<PluginUpdate>(r#"{"enabled":null}"#)
                .unwrap()
                .enabled,
            None
        );
        assert!(serde_json::from_str::<PluginUpdate>(r#"{"config":{}}"#).is_err());
        assert!(serde_json::from_str::<PluginUpdate>(r#"{"enable":true}"#).is_err());
        assert!(serde_json::from_str::<PluginUpdate>(r#"{"enabled":"yes"}"#).is_err());
    }
}
