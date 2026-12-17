//! `/api/extensions` 的 **API 投影**（wire），不是 `catalog.json` / `oink.ext/1` 的规范 schema。
//!
//! 规范、权限与 runtime 契约 owner 是 `oink-extensions`；拉取/验签/安装/回滚/settings/fetch 策略在 core；
//! 这里只放 core 与 canvas 逐字解析的响应/请求形状。`RuntimeManifest` 来自 [`crate::ext::model`]。

use serde::{Deserialize, Serialize};
use serde_json::Value;

use std::collections::BTreeMap;

use crate::ext::model::RuntimeManifest;

/// catalog 状态：正常可用。
pub const CATALOG_STATE_READY: &str = "ready";
/// catalog 状态：上次刷新失败，带 `error`（可能同时带缓存内容）。
pub const CATALOG_STATE_ERROR: &str = "error";
/// catalog 状态：尚未取过。
pub const CATALOG_STATE_MISSING: &str = "missing";

/// `GET /api/extensions`：已安装扩展的运行时投影 + catalog 投影。
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtensionsPayload {
    pub extensions: Vec<RuntimeManifest>,
    pub catalog: Option<ExtCatalogView>,
}

/// 设置 → Extensions 的 catalog 视图。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtCatalogView {
    /// `ready` / `error` / `missing`（见 [`CATALOG_STATE_READY`] 等）。
    pub state: String,
    pub source: Option<String>,
    pub checked_at: Option<i64>,
    pub error: Option<String>,
    pub dev: bool,
    pub extensions: Vec<ExtCatalogItem>,
    pub installed: Vec<ExtInstalledItem>,
}

/// catalog 里的一项扩展。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtCatalogItem {
    pub id: String,
    pub name: String,
    pub summary: Option<String>,
    pub author: String,
    pub homepage: Option<String>,
    pub latest: String,
    pub versions: Vec<ExtCatalogVersion>,
    pub installed_version: Option<String>,
    pub installed_versions: Vec<String>,
    pub update_available: bool,
    pub needs_host: bool,
}

/// catalog 里的一个版本。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtCatalogVersion {
    pub version: String,
    pub min_host: String,
    pub api_version: u32,
    pub permissions: Vec<String>,
    pub outbound_hosts: Vec<String>,
    pub size: u64,
    pub url: String,
    pub published_at: String,
    pub changelog: Option<String>,
    pub needs_host: bool,
}

/// 已安装扩展的投影（`ExtensionsPayload.catalog.installed`）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtInstalledItem {
    pub id: String,
    pub name: String,
    /// 包内相对图标路径（manifest 声明时）。
    pub icon: Option<String>,
    pub version: String,
    pub active_version: String,
    pub installed_versions: Vec<String>,
    pub enabled: bool,
    pub permissions: Vec<String>,
    pub outbound_hosts: Vec<String>,
    pub settings: Value,
}

/// `POST /api/extensions/{id}/install` 的请求体。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtInstallRequest {
    pub version: Option<String>,
    pub accept_permissions: bool,
}

/// install / update 的结果。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtInstallResult {
    pub id: String,
    pub version: String,
    pub installed_versions: Vec<String>,
    pub permissions: Vec<String>,
}

/// rollback 的结果（与 install 同形但不回 permissions）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtRollbackResult {
    pub id: String,
    pub version: String,
    pub installed_versions: Vec<String>,
}

/// uninstall 的结果。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtUninstallResult {
    pub id: String,
    pub uninstalled: bool,
}

/// `POST /api/extensions/{id}/fetch` 的请求体（`svc.fetch` 转发）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtFetchRequest {
    pub url: String,
    pub method: Option<String>,
    pub headers: Option<BTreeMap<String, String>>,
    pub body: Option<String>,
}

/// `POST /api/extensions/{id}/fetch` 的响应：上游状态码、内容类型与文本体。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtFetchResponse {
    pub status: u16,
    pub ok: bool,
    pub content_type: String,
    pub body: String,
}

/// `PUT /api/extensions/{id}/settings` 的请求体。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExtSettingsBody {
    pub settings: Value,
}

/// `GET` / `PUT /api/extensions/{id}/settings` 的响应。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExtSettingsResponse {
    pub id: String,
    pub settings: Value,
}

/// 扩展端点错误体；安装/权限变更类错误可带 `permissions`。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ExtErrorBody {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<String>>,
}

/// 扩展端点统一错误信封 `{"error":{"code","message","permissions"?}}`。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExtErrorEnvelope {
    pub error: ExtErrorBody,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_view_round_trips_with_defaults() {
        let view = ExtCatalogView {
            state: CATALOG_STATE_READY.into(),
            source: Some("dev".into()),
            checked_at: Some(7),
            dev: true,
            extensions: vec![ExtCatalogItem {
                id: "oink.demo".into(),
                name: "Demo".into(),
                author: "Oink".into(),
                latest: "1.0.0".into(),
                versions: vec![ExtCatalogVersion {
                    version: "1.0.0".into(),
                    min_host: "0.1.0".into(),
                    api_version: 1,
                    size: 42,
                    url: "https://example/demo.zip".into(),
                    published_at: "2026-01-01T00:00:00Z".into(),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            installed: vec![ExtInstalledItem {
                id: "oink.demo".into(),
                name: "Demo".into(),
                version: "1.0.0".into(),
                active_version: "1.0.0".into(),
                enabled: true,
                settings: serde_json::json!({}),
                ..Default::default()
            }],
            ..Default::default()
        };
        let wire = serde_json::to_value(&view).unwrap();
        assert_eq!(wire["state"], CATALOG_STATE_READY);
        assert_eq!(wire["extensions"][0]["latest"], "1.0.0");
        assert_eq!(serde_json::from_value::<ExtCatalogView>(wire).unwrap(), view);

        let empty: ExtCatalogView = serde_json::from_str(r#"{"state":"missing"}"#).unwrap();
        assert_eq!(empty.state, CATALOG_STATE_MISSING);
        assert!(empty.extensions.is_empty());
    }

    #[test]
    fn install_and_result_shapes_round_trip() {
        let req: ExtInstallRequest = serde_json::from_value(serde_json::json!({"acceptPermissions": true})).unwrap();
        assert_eq!(req.version, None);
        assert!(req.accept_permissions);

        let result = ExtInstallResult {
            id: "oink.demo".into(),
            version: "1.0.0".into(),
            installed_versions: vec!["1.0.0".into()],
            permissions: vec!["network".into()],
        };
        let wire = serde_json::to_value(&result).unwrap();
        assert_eq!(wire["installedVersions"][0], "1.0.0");
        assert_eq!(serde_json::from_value::<ExtInstallResult>(wire).unwrap(), result);

        let uninstall = ExtUninstallResult {
            id: "oink.demo".into(),
            uninstalled: true,
        };
        assert_eq!(
            serde_json::to_value(&uninstall).unwrap(),
            serde_json::json!({ "id": "oink.demo", "uninstalled": true })
        );
    }

    #[test]
    fn extensions_payload_tolerates_missing_catalog() {
        let payload: ExtensionsPayload = serde_json::from_str(r#"{"extensions":[]}"#).unwrap();
        assert!(payload.extensions.is_empty());
        assert!(payload.catalog.is_none());
    }

    #[test]
    fn fetch_settings_and_error_shapes_round_trip() {
        let req: ExtFetchRequest = serde_json::from_str(
            r#"{"url":"https://example.com","method":"POST","headers":{"accept":"application/json"},"body":"{}"}"#,
        )
        .unwrap();
        assert_eq!(req.method.as_deref(), Some("POST"));
        assert_eq!(
            req.headers.as_ref().unwrap().get("accept").map(String::as_str),
            Some("application/json")
        );

        let resp = ExtFetchResponse {
            status: 200,
            ok: true,
            content_type: "application/json".into(),
            body: "{}".into(),
        };
        let wire = serde_json::to_value(&resp).unwrap();
        assert_eq!(wire["contentType"], "application/json");
        assert_eq!(serde_json::from_value::<ExtFetchResponse>(wire).unwrap(), resp);

        let body = ExtSettingsBody {
            settings: serde_json::json!({"a": 1}),
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            serde_json::json!({"settings": {"a": 1}})
        );
        let saved = ExtSettingsResponse {
            id: "x".into(),
            settings: serde_json::json!({"a": 1}),
        };
        assert_eq!(serde_json::to_value(&saved).unwrap()["id"], "x");

        let err = ExtErrorEnvelope {
            error: ExtErrorBody {
                code: "PERMISSIONS_CHANGED".into(),
                message: "changed".into(),
                permissions: Some(vec!["network".into()]),
            },
        };
        let wire = serde_json::to_value(&err).unwrap();
        assert_eq!(wire["error"]["permissions"][0], "network");
        assert_eq!(serde_json::from_value::<ExtErrorEnvelope>(wire).unwrap(), err);
    }

    #[test]
    fn extension_error_codes_match_runtime_contract() {
        assert_eq!(crate::types::ext_error::UNKNOWN_EXTENSION, "UNKNOWN_EXTENSION");
        assert_eq!(crate::types::ext_error::NETWORK_PERMISSION, "NETWORK_PERMISSION");
        assert_eq!(crate::types::ext_error::HOST_NOT_ALLOWED, "HOST_NOT_ALLOWED");
        assert_eq!(crate::types::ext_error::SETTINGS_INVALID, "SETTINGS_INVALID");
        assert_eq!(crate::types::ext_error::PERMISSIONS_CHANGED, "PERMISSIONS_CHANGED");
        assert_eq!(crate::types::ext_error::PAYLOAD_TOO_LARGE, "PAYLOAD_TOO_LARGE");
    }
}
