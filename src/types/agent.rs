//! Agent 设置与接入配置的 wire 形状（`agent.json`、`/api/agent/*`）。

use serde::{Deserialize, Serialize};

/// 单次工具调用可影响卡片数的**可设范围**（服务端校验用；界面**不暴露**这个数字，见下方默认值）。
pub const MIN_AGENT_CARDS_PER_CALL: usize = 5;
/// 见 [`MIN_AGENT_CARDS_PER_CALL`]。
pub const MAX_AGENT_CARDS_PER_CALL: usize = 100;
/// **默认单次上限 = 100**（= 上限本身，"开箱即用"就是最宽松的一档）。
///
/// **设置页不暴露这个数字**：它是个"拧错了会静默变差"的旋钮（调太小不报错，只让 agent 悄悄多做几轮），真正有意义的同意动作是那三个分组开关。默认值对齐 [`crate::ops::MAX_OPS`]：同一套事务 / `rev` / 事件机制下"一次 100 张一个事务"已被认为是安全的，agent 的写没有理由更保守。
/// 撞上上限时错误里带生效数字 + "拆小一点"，且这个数字写在工具描述里。**字段本身留着**（`agent.json` 与 `PUT /api/agent/settings` 照旧）：对外契约只加不减（`PRINCIPLES.md §4` 约束 16）。
pub const DEFAULT_AGENT_CARDS_PER_CALL: usize = 100;

fn default_true() -> bool {
    true
}

/// **给客户端贴的那几段接入配置**（`GET /api/agent/client-config`，`docs/contract/api/`）。
///
/// **为什么由服务端生成**：可执行文件的**绝对路径**只有服务端知道（桌面版在 `.app` 里拉起同一个二进制，`oinkd` 不在用户 PATH 上）；端口可配（`--port`），URL 得从请求的 `Host` 取；Windows 反斜杠的 JSON 转义交给 `serde_json`。
/// **三段里都不含访问令牌**（令牌由用户自己决定要不要写进客户端配置）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpClientConfig {
    /// `mcpServers` 那段 JSON（社区通用形状：Claude Desktop / Cursor / Cline / Claude Code 的 `.mcp.json`）。
    pub json: String,
    /// Claude Code 的一行命令（`claude mcp add -s user oink -- "<可执行文件>" mcp`）。**`-s user` 不能省**：`claude mcp add` 默认作用域是 `local`（只在运行命令的那个项目里生效），而 Oink 是整机工具（`oink-core/src/server/transport/routes/mcp.rs` 的 `client_config` 有详细理由）。
    pub claude_command: String,
    /// Streamable HTTP 的两行：端点 + 请求头（`http://127.0.0.1:<端口>/api/mcp` 与 `Authorization: Bearer <token>`）。**片段里是 `<token>` 占位符**，真令牌由用户自己复制（`?token=` 这种写法不支持，会进浏览器历史与日志）。
    pub http_snippet: String,
}

/// **访问令牌 + 它的落盘位置**（三个令牌端点共用的响应形状，`docs/contract/api/`）。
///
/// 设置页那一栏**不打码、也没有「显示 / 隐藏」**，并多一行「存放位置：<路径>」；路径只能由服务端给（数据目录会被 `--data-dir` 覆盖、桌面版跟着壳走，前端拼不出来）。`token = None` = **从没生成过**（总开关没开过），此时 `path` 仍然有效。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TokenInfo {
    /// 访问令牌本身；`None` = 还没生成过。
    pub token: Option<String>,
    /// `<数据目录>/token` 的绝对路径。
    pub path: String,
}

/// **agent 设置**（`GET/PUT /api/agent/settings`）：Settings → MCP access 那一栏的全部设置。
///
/// 三类字段，服务端角色不同：
/// - **总开关**（`enabled`）：`/api/mcp` 的第一道门，关着 → **403 `AGENT_DISABLED`**。**默认关**（[ADR-0001](https://github.com/hagridious/oink-umbrella/blob/main/docs/decisions/0001-mcp-access-switch-split.md)）：它是用户的**同意动作**，访问令牌只是**凭据**（惰性生成、此后永续；**关闭不删令牌**）。
/// - **网关策略**（`read`/`write`/`delete`/`maxCards`/`act`/`sensitiveOk`）：服务端**强制**，关掉的组与动作工具不出现、硬调回 `DISABLED`。
/// - **兼容占位**（`followView`）：设置页已无开关，服务端归一到 true 且不参与放行判断。
///
/// 落盘在数据目录的 `agent.json`（与令牌同目录、原子写、**不入库**，见 `docs/notes/mcp.md §5.2`），是**前后端共用的一份 wire 形状**（camelCase）。整份读写，文件里**缺键 = 取默认**（`enabled` 落在"关"上，fail-closed）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentSettings {
    /// **总开关**（默认关）：用户同意"AI agent 可以接入"。关着 → `/api/mcp` 403 `AGENT_DISABLED`。
    /// 从关变开时，服务端**顺带生成**访问令牌（惰性生成；已有就沿用）。
    pub enabled: bool,
    /// 读组：`list_collections` / `current_collection` / `get_collection` / `get_item` / `search` 等
    pub read: bool,
    /// 写组：`create_items` / `update_item` / `update_placements` / `write_group` 等
    pub write: bool,
    /// 删除组：`delete_items` / `trash_group` / `delete_collection`（软删进回收站，可恢复；服务端不询问）
    pub delete: bool,
    /// **MCP 外部客户端只读**（默认关 = 可写）：只影响 `/api/mcp`，不影响 Oink 自己的 Agent。
    /// 内置 Agent 能不能写由**会话的 access** 决定（`SessionAccess`）。
    #[serde(default)]
    pub mcp_read_only: bool,
    /// **动作工具总开关**（默认开）：关掉 → 扩展动作工具不进 `tools/list`，硬调回 `DISABLED`。
    #[serde(default = "default_true")]
    pub act: bool,
    /// **放行敏感动作的扩展 id**（`actions[].sensitive` 只在这些扩展上出现在 MCP 工具面）。
    #[serde(default)]
    pub sensitive_ok: Vec<String>,
    /// 单次调用最多影响几张卡（[`MIN_AGENT_CARDS_PER_CALL`]-[`MAX_AGENT_CARDS_PER_CALL`]）。
    pub max_cards: usize,
    /// **跟随视角（固定开）**：agent 改动当前板上的卡时画布自动平移过去；用户一手动平移/缩放就暂停（下一轮重新武装），见 `docs/notes/mcp.md §5.5`。
    ///
    /// **字段只为兼容保留**：服务端读写都归一到 `true`，旧 `agent.json` 的 `false` 不再生效。跨板改动不自动切板（由胶囊点击进入）。
    pub follow_view: bool,
    /// **插件能力开关**（规格 `features/28`，机制 `docs/notes/plugins.md §4`）：`{"<能力 id>": true/false}`。
    ///
    /// 一张表而不是一排字段：加插件不必改权限结构的形状、也不必动 [`Default`]；**缺键 = 取该能力自己的 `enabled_by_default()`**（`docs/notes/plugins.md §3`）。键是能力的稳定 id（`canvas` / `web-search`…），同时进 API 与配置文件。
    ///
    /// **它借住在这份文件里，但两个接口都不归这里**（`docs/notes/plugins.md §4.1`）：**读**只有 `GET /api/plugins`（`GET /api/agent/settings` 带出它只是整份序列化的副产物，**不许**从那里读）；**写**只有 `PUT /api/plugins/{id}`。`PUT /api/agent/settings` 必须**保留**它、并**拒绝** body 里的它（两条都有单测钉住）。
    pub capabilities: std::collections::HashMap<String, bool>,
}

impl Default for AgentSettings {
    /// 默认**关总开关** + 三个分组全开 + [`DEFAULT_AGENT_CARDS_PER_CALL`] + 跟随。
    ///
    /// 总开关关：新安装必须 fail-closed（"没有令牌 = 从没启用过"，ADR-0001）；**缺 `enabled` 键也当关**，不从"令牌在不在"推断用户意图（`oink-core/src/server/transport/auth.rs` 的 `read_agent_settings`）。三个分组开关全开：总开关本身就是"我同意接入"的动作，它们是拿来**收窄**的。
    ///
    /// **`capabilities` 默认空表**：缺键 = 取该能力自己的默认值（`oink-core/src/server/capabilities/plugins/types.rs` 的 `Snapshot::capability_enabled`），所以**这里不写任何能力名**（`docs/notes/plugins.md §3`）。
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
