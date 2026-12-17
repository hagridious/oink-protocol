//! SSE 事件名、来源取值与事件载荷的 wire 形状。
//!
//! 事件 ABI 的机制见 `docs/notes/mcp.md`；这里只放两端共用的名字与字段。

use serde::{Deserialize, Serialize};

// **为什么这些事件类型和事件名住在这里**：它们是**两端共用的契约**，服务端 `oink-core/crates/oink-store/src/data/events.rs` 发、客户端 `oink-canvas/ui/src/store/events.rs` 收。
// 两边各写一份时，服务端改个字段名**编译期毫无反应**，客户端只会静默退化（"正在读"或"文档刷新变 no-op"）。
// 与 `AgentSettings` / `McpClientConfig` 同一口径：**跨端 wire 形状放本 crate 的 `types`**（画布的 `Card` 是不跨端的视图模型，住画布仓）。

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
/// `session-event`：**一个 Agent 会话的事件流**（规格 `features/27 §3.2`，机制 `docs/notes/agent-runtime.md §4`）。
///
/// **一条事件类型、一个带标签的载荷**：前端只订阅一个名字、按 [`crate::types::ChatEvent`] 的标签分发；与 `cards-changed` / `agent-activity` / `assets-changed` 并列（**不补发、无 `id:`**：流是当下的事，重放"三分钟前的一个 token"没有意义）。
pub const EVENT_SESSION: &str = "session-event";

/// **卡片事件的来源**（`docs/contract/data/storage.md` 的来源约定，也是客户端**唯一的身份判据**）。
///
/// `user` = **本窗口自己的写**：服务端**先广播、后回响应**，所以客户端收到 `user` 的卡片事件时本地基线可能还没推进，一律**直接忽略**（结果以响应为准，每条写路径都从响应里换新 `ETag`）。`agent` = **MCP 那边的写**，只有它需要被采纳、也只有它打黄框（只认一个本地客户端窗口）。
pub const ORIGIN_USER: &str = "user";
/// 见 [`ORIGIN_USER`]：agent（MCP）的写。
pub const ORIGIN_AGENT: &str = "agent";

/// 一条 `cards-changed` 事件（SSE 的 `data:` 内容，camelCase）。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    /// 全局递增游标（= SSE 的 `id:`，也是 `Last-Event-ID` 的语义）。**两端都不进 JSON**：
    /// 服务端把它放进 SSE 的 `id:` 行，客户端从 `Last-Event-ID` 那条路拿。
    #[serde(skip)]
    pub seq: u64,
    /// 变的是哪块板
    pub board_id: String,
    /// 写完之后这块板的 `rev`（客户端据此跳过已经看到过的那一版）
    pub rev: String,
    /// [`ORIGIN_USER`] / [`ORIGIN_AGENT`]，**客户端拿它当身份判据**（只有 `agent` 会被采纳 + 打黄框）
    pub origin: String,
    /// 变化的卡片 id（新建/修改的；软删与硬删在这里也列出）
    pub changed_card_ids: Vec<String>,
    /// 变化的分组 id（新建/修改/软删/硬删）。与卡片分开，客户端据此刷新 `/canvas` 的 groups。
    #[serde(default)]
    pub changed_group_ids: Vec<String>,
    /// 发起写的客户端标识（`X-Oink-Client`）；空 = 没有标识（MCP/脚本）。客户端据此忽略自己的回声。
    #[serde(default)]
    pub client_id: String,
}

/// **一次 agent 工具调用的"开始/结束"**（header 上的「agent 正在操作」胶囊）。
///
/// - `action` = **工具分组**（`read`/`write`/`delete`/`annotate`，来自 `oink-core/src/server/capabilities/tools/registry.rs` 的 `group_of`），胶囊按它取词、**不把工具名给用户看**（`docs/contract/ui/wording.md`）；工具名仍进日志（`tool`）。
/// - `phase` = `start` / `end`：**客户端自己决定显示多久**（快调用也要"闪一下"才看得见）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentActivity {
    /// 哪块板（库级读是空串；口径见 `oink-core/src/server/capabilities/tools/mcp_tools.rs` 的 `activity_board`）
    pub board_id: String,
    /// `read` / `write` / `delete` / `annotate`（工具分组）
    pub action: String,
    /// `start` / `end`
    pub phase: String,
    /// 工具名（`create_items`…）：给日志/调试用，界面不显示
    #[serde(default)]
    pub tool: String,
}

/// **一个附件的字节变了**：客户端重取 `GET /api/assets/{id}`；note 正文不在这里。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AssetChanged {
    /// 变的是哪份附件（= 附件卡 `data.assetId`）
    pub asset_id: String,
}

/// **画板结构变了**（`boards-changed`）：只有 `boardId`，客户端据此重拉画板树
///（名称/底色/图标/落点都在树里，不把整块画板塞进事件）。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BoardChanged {
    /// 变的是哪块板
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

/// **请页面执行一次动作**（`action-request`）：服务端登记 pending 后推这条，页面用
/// `POST /api/action-results/{id}` 交回结果。字段名两端共用这一份。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ActionRequest {
    pub id: String,
    pub card_id: String,
    pub action: String,
    #[serde(default)]
    pub params: serde_json::Value,
}
