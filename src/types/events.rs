//! SSE 事件名、来源取值与事件载荷的 wire 形状。事件 ABI 机制见 `docs/notes/mcp.md`。

use serde::{Deserialize, Serialize};

// 这些事件类型与事件名是两端共用的契约（服务端 `oink-core/crates/oink-store/src/data/events.rs` 发、
// 客户端 `oink-canvas/ui/src/store/events.rs` 收），跨端 wire 形状放本 crate 的 `types`。

/// `cards-changed`：某块板的卡片变了（可补发，带全局 `id:`）。
pub const EVENT_CARDS_CHANGED: &str = "cards-changed";
/// `agent-activity`：一次 MCP 工具调用的开始/结束（**不进补发环**）。
pub const EVENT_AGENT_ACTIVITY: &str = "agent-activity";
/// `assets-changed`：某个附件的字节变了（**不进补发环**）。
pub const EVENT_ASSETS_CHANGED: &str = "assets-changed";
/// `boards-changed`：画板结构变了（**不进补发环**；没有 `rev`，客户端重拉整棵树）。
pub const EVENT_BOARDS_CHANGED: &str = "boards-changed";
/// `annotations-changed`：某张卡上的批注变了（**不进补发环**）。
pub const EVENT_ANNOTATIONS_CHANGED: &str = "annotations-changed";
pub const EVENT_CONTACTS_CHANGED: &str = "contacts-changed";
/// `action-request`：服务端请页面执行一次动作（**不进补发环**：只对当下有效）。
/// 页面 `POST /api/action-results/{id}` 交回结果；没有页面订阅时服务端回 `UI_UNAVAILABLE`。
pub const EVENT_ACTION_REQUEST: &str = "action-request";
/// `session-event`：一个 Agent 会话的事件流（机制 `docs/notes/agent-runtime.md §4`）。前端只订阅一个名字、
/// 按 [`crate::types::ChatEvent`] 的标签分发；不补发、无 `id:`（重放旧 token 没有意义）。
pub const EVENT_SESSION: &str = "session-event";

/// 卡片事件的来源（`docs/contract/data/storage.md`），客户端唯一的身份判据：`user` = 本窗口自己的写
/// （先广播后回响应，客户端直接忽略，以响应为准）；`agent` = MCP 的写，只有它被采纳、打黄框。
pub const ORIGIN_USER: &str = "user";
/// 见 [`ORIGIN_USER`]：agent（MCP）的写。
pub const ORIGIN_AGENT: &str = "agent";

/// 一条 `cards-changed` 事件（SSE 的 `data:` 内容，camelCase）。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    /// 全局递增游标（= SSE 的 `id:`，`Last-Event-ID` 语义）；两端都不进 JSON。
    #[serde(skip)]
    pub seq: u64,
    pub board_id: String,
    /// 写完之后这块板的 `rev`（客户端据此跳过已看过的版本）。
    pub rev: String,
    /// [`ORIGIN_USER`] / [`ORIGIN_AGENT`]；只有 `agent` 会被采纳 + 打黄框。
    pub origin: String,
    /// 变化的卡片 id（新建 / 修改；软删与硬删也列出）。
    pub changed_card_ids: Vec<String>,
    /// 变化的分组 id（新建 / 修改 / 软删 / 硬删），客户端据此刷新 `/canvas` 的 groups。
    #[serde(default)]
    pub changed_group_ids: Vec<String>,
    /// 发起写的客户端标识（`X-Oink-Client`）；空 = MCP/脚本。客户端据此忽略自己的回声。
    #[serde(default)]
    pub client_id: String,
}

/// 一次 agent 工具调用的开始/结束（header 上的「agent 正在操作」胶囊）。
/// `action` = 工具分组（`oink-core/src/server/capabilities/tools/registry.rs` 的 `group_of`），胶囊按它取词、
/// 不把工具名给用户看；`phase` = `start` / `end`，客户端自己决定显示多久。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentActivity {
    /// 哪块板（库级读是空串；见 `oink-core/src/server/capabilities/tools/mcp_tools.rs` 的 `activity_board`）。
    pub board_id: String,
    pub action: String,
    pub phase: String,
    /// 工具名：给日志 / 调试用，界面不显示。
    #[serde(default)]
    pub tool: String,
}

/// 一个附件的字节变了：客户端重取 `GET /api/assets/{id}`；note 正文不在这里。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AssetChanged {
    /// 变的是哪份附件（= 附件卡 `data.assetId`）。
    pub asset_id: String,
}

/// 画板结构变了（`boards-changed`）：只有 `boardId`，客户端据此重拉画板树。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BoardChanged {
    pub board_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AnnotationsChanged {
    pub target_kind: String,
    pub target_id: String,
    pub annotation_id: String,
    pub change: String,
    pub count: u32,
    pub origin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ContactsChanged {
    pub contact_id: String,
    pub kind: String,
}

/// 请页面执行一次动作（`action-request`）：服务端登记 pending 后推这条，页面用
/// `POST /api/action-results/{id}` 交回结果。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ActionRequest {
    pub id: String,
    pub card_id: String,
    pub action: String,
    #[serde(default)]
    pub params: serde_json::Value,
}
