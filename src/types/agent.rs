//! Agent 设置与接入配置的 wire 形状（`agent.json`、`/api/agent/*`）。

use serde::{Deserialize, Serialize};

/// 单次工具调用可影响卡片数的可设范围（服务端校验用；界面不暴露）。
pub const MIN_AGENT_CARDS_PER_CALL: usize = 5;
/// 见 [`MIN_AGENT_CARDS_PER_CALL`]。
pub const MAX_AGENT_CARDS_PER_CALL: usize = 100;
/// 默认单次上限 = 上限本身，对齐 [`crate::ops::MAX_OPS`]；设置页不暴露这个数字。撞上上限时错误带生效数字。
/// 字段本身留着（`agent.json` 与 `PUT /api/agent/settings` 照旧），契约只加不减。
pub const DEFAULT_AGENT_CARDS_PER_CALL: usize = 100;

fn default_true() -> bool {
    true
}

/// 给客户端贴的几段接入配置（`GET /api/agent/client-config`）。由服务端生成：可执行文件绝对路径、端口、
/// 请求 `Host` 只有服务端知道；三段都不含访问令牌。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpClientConfig {
    /// `mcpServers` 那段 JSON（Claude Desktop / Cursor / Cline / Claude Code 的 `.mcp.json`）。
    pub json: String,
    /// Claude Code 的一行命令（`claude mcp add -s user oink -- "<可执行文件>" mcp`）。`-s user` 不能省：
    /// 默认作用域是 `local`，而 Oink 是整机工具（`oink-core/src/server/transport/routes/mcp.rs` 的 `client_config`）。
    pub claude_command: String,
    /// Streamable HTTP 的两行：端点 + 请求头；`<token>` 是占位符（`?token=` 会进浏览器历史与日志）。
    pub http_snippet: String,
}

/// 访问令牌 + 落盘位置（三个令牌端点共用）。设置页不打码，并显示「存放位置」；
/// `token = None` = 从没生成过（总开关没开过），此时 `path` 仍然有效。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TokenInfo {
    /// `None` = 还没生成过。
    pub token: Option<String>,
    /// `<数据目录>/token` 的绝对路径。
    pub path: String,
}

/// agent 设置（`GET/PUT /api/agent/settings`）：总开关（`enabled`）是同意动作，默认关、失败关闭；
/// `read`/`write`/`delete`/`maxCards`/`act`/`sensitiveOk` 是服务端强制的网关策略；`followView` 是兼容占位。
/// 落盘在数据目录的 `agent.json`（与令牌同目录、原子写、不入库，见 `docs/notes/mcp.md §5.2`），
/// 缺键 = 取默认；访问令牌只是凭据（惰性生成、关闭不删）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentSettings {
    /// 总开关（默认关）：关着 → `/api/mcp` 403 `AGENT_DISABLED`；从关变开时顺带生成访问令牌。
    pub enabled: bool,
    /// 读组：`list_collections` / `current_collection` / `get_collection` / `get_item` / `search` 等。
    pub read: bool,
    /// 写组：`create_items` / `update_item` / `update_placements` / `write_group` 等。
    pub write: bool,
    /// 删除组：`delete_items` / `trash_group` / `delete_collection`（软删进回收站，可恢复）。
    pub delete: bool,
    /// MCP 外部客户端只读（默认关 = 可写）；只影响 `/api/mcp`，内置 Agent 由会话的 `SessionAccess` 决定。
    #[serde(default)]
    pub mcp_read_only: bool,
    /// 动作工具总开关（默认开）：关掉 → 扩展动作工具不进 `tools/list`，硬调回 `DISABLED`。
    #[serde(default = "default_true")]
    pub act: bool,
    /// 放行敏感动作的扩展 id（`actions[].sensitive` 只在这些扩展上出现在 MCP 工具面）。
    #[serde(default)]
    pub sensitive_ok: Vec<String>,
    /// 单次调用最多影响几张卡（[`MIN_AGENT_CARDS_PER_CALL`]-[`MAX_AGENT_CARDS_PER_CALL`]）。
    pub max_cards: usize,
    /// 跟随视角（固定开）：agent 改动当前板时画布自动平移，用户手动平移/缩放就暂停（见 `docs/notes/mcp.md §5.5`）。
    /// 字段只为兼容保留：读写都归一到 `true`；跨板改动不自动切板。
    pub follow_view: bool,
    /// 插件能力开关（机制 `docs/notes/plugins.md §4`）：`{"<能力 id>": true/false}`；缺键 = 取该能力的
    /// `enabled_by_default()`。读写都不走这份文件：读只有 `GET /api/plugins`，写只有 `PUT /api/plugins/{id}`；
    /// `PUT /api/agent/settings` 必须保留它、并拒绝 body 里的它。
    pub capabilities: std::collections::HashMap<String, bool>,
}

impl Default for AgentSettings {
    /// 默认：总开关关（fail-closed，缺 `enabled` 键也当关，见 `oink-core/src/server/transport/auth.rs` 的
    /// `read_agent_settings`）、三个分组全开、`DEFAULT_AGENT_CARDS_PER_CALL`、跟随；`capabilities` 空表
    /// （缺键取各能力默认，见 `oink-core/src/server/capabilities/plugins/types.rs` 的 `Snapshot::capability_enabled`）。
    fn default() -> Self {
        Self {
            enabled: false,
            read: true,
            write: true,
            delete: true,
            mcp_read_only: false,
            act: true,
            sensitive_ok: Vec::new(),
            max_cards: DEFAULT_AGENT_CARDS_PER_CALL,
            follow_view: true,
            capabilities: std::collections::HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn agent_settings_defaults_are_fail_closed_and_wire_shaped() {
        let defaults: AgentSettings = serde_json::from_value(json!({})).expect("missing keys take defaults");
        assert_eq!(defaults, AgentSettings::default());
        assert!(!defaults.enabled, "总开关必须 fail-closed");
        assert!(defaults.read && defaults.write && defaults.delete);
        assert!(defaults.act);
        assert!(!defaults.mcp_read_only);
        assert_eq!(defaults.max_cards, DEFAULT_AGENT_CARDS_PER_CALL);
        assert!(defaults.follow_view);
        assert!(defaults.sensitive_ok.is_empty() && defaults.capabilities.is_empty());

        let wire = serde_json::to_value(&defaults).unwrap();
        assert_eq!(wire["maxCards"], 100);
        assert_eq!(wire["followView"], true);
        assert_eq!(wire["mcpReadOnly"], false);
        assert_eq!(wire["sensitiveOk"], json!([]));
        assert_eq!(wire["capabilities"], json!({}));
    }

    #[test]
    fn client_config_and_token_info_round_trip_camel_case() {
        let config = McpClientConfig {
            json: "{}".into(),
            claude_command: "claude mcp add oink".into(),
            http_snippet: "http://127.0.0.1:8078/api/mcp".into(),
        };
        let wire = serde_json::to_value(&config).unwrap();
        assert_eq!(wire["claudeCommand"], "claude mcp add oink");
        assert_eq!(wire["httpSnippet"], "http://127.0.0.1:8078/api/mcp");
        assert_eq!(serde_json::from_value::<McpClientConfig>(wire).unwrap(), config);

        let token = TokenInfo {
            token: None,
            path: "/tmp/oink/token".into(),
        };
        let wire = serde_json::to_value(&token).unwrap();
        assert!(wire["token"].is_null());
        assert_eq!(serde_json::from_value::<TokenInfo>(wire).unwrap(), token);
    }
}
