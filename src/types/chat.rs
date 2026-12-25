//! Agent 会话的 wire 形状（`EVENT_SESSION` 载荷与 `/api/boards/*/sessions/*`）。
//! 事件名常量在 `types/events.rs` 的 `EVENT_*`；机制见 `docs/notes/agent-runtime.md §4/§9`，
//! 规格见 `oink-umbrella/docs/features/27-built-in-agent.md §6/§7`。

use serde::{Deserialize, Serialize};

pub use super::errors::chat_error;
pub use super::llm::{LlmConfigUpdate, LlmConfigView, LlmProbeOutcome, TestConfigBody};

// ---------------------------------------------------------------- Agent 的对话框（流）

/// 会话流里的一条事件（`EVENT_SESSION` 的载荷）；`boardId` 永远在，前端按它归到哪块板的对话框。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", rename_all_fields = "camelCase")]
pub enum ChatEvent {
    /// 这一轮开始（前端进入运行态）。
    Started {
        board_id: String,
        /// 一块板可以有多个会话。
        session_id: String,
        /// 用户这次说的话，以服务端这份为准。
        text: String,
    },
    /// Agent 的文字增量（拼接是前端的事）。
    Delta {
        board_id: String,
        session_id: String,
        text: String,
    },
    /// 一次工具调用开始。
    ToolStart {
        board_id: String,
        session_id: String,
        /// 界面不显示，只用来配对开始/结束。
        tool: String,
        /// 工具分组：`read` / `write` / `delete`。
        action: String,
        /// 这次碰的是谁（名字或数量兜底；空串 = 说不出具体是谁），与 `ChatToolNote.detail` 同口径。
        detail: String,
    },
    /// 一次工具调用结束（无论成功还是工具执行错误都要发）。
    ToolEnd {
        board_id: String,
        session_id: String,
        tool: String,
        action: String,
        detail: String,
        is_error: bool,
    },
    /// 这一轮正常结束。
    Finished {
        board_id: String,
        session_id: String,
        /// `stop`（模型说完）/ `tool_limit`（到轮数上限）/ `cancelled`（用户停止）。
        reason: String,
        /// 供应商报了就带。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        usage: Option<ChatUsage>,
    },
    /// 逐步档：一次写/删在等用户回答。
    ApprovalRequest {
        board_id: String,
        session_id: String,
        /// 回答时原样带回。
        id: String,
        tool: String,
        action: String,
        detail: String,
    },
    /// 这次审批已有答案（`allow` / `skip` / `cancelled`）。
    ApprovalResolved {
        board_id: String,
        session_id: String,
        /// 与请求同一个 id。
        id: String,
        decision: String,
    },
    /// 这一轮失败：`code` 给前端判类，`message` 是人话（可含服务商原话）。
    Failed {
        board_id: String,
        session_id: String,
        /// 见 [`chat_error`]。
        code: String,
        message: String,
    },
}

/// 一轮的 token 用量（两个方言归一后的形状）。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChatUsage {
    pub prompt: u64,
    pub completion: u64,
}

/// 对话框里的一条记录（界面渲染用；与送模型的 `Message` 分开）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatEntry {
    /// 这块板的第几条；界面用 `?after=<seq>` 只拉新的那几条。
    #[serde(default)]
    pub seq: u64,
    /// `user` / `agent` / `system`（`system` 渲染上下文被裁等提示）。
    pub role: String,
    pub text: String,
    /// 只有 agent 的消息会有工具时间线。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ChatToolNote>,
    /// 这一条之后还在跑吗（决定要不要继续拉、显示正在想）。
    #[serde(default)]
    pub running: bool,
    /// Unix 毫秒，服务端入列时盖一次（客户端不猜时间）；缺省 0 = 老记录，界面不显示时间。
    #[serde(default)]
    pub ts: u64,
}

/// 时间线上的一条工具记录（给用户看的是人话，不含工具名与 JSON）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatToolNote {
    /// `read` / `write` / `delete` / `annotate`。
    pub action: String,
    /// 卡片/画板的名字或数量兜底（`oink-core/src/server/agent/loop.rs` 的 `tool_detail`）；
    /// 空串 = 老会话没有这个字段，前端退回「动作 + 计数」。
    #[serde(default)]
    pub detail: String,
    pub is_error: bool,
}

/// `GET /api/boards/{boardId}/sessions` 里的一项（不含正文）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionMeta {
    /// 路径与文件名都用它；标题可变，id 不变。
    pub id: String,
    /// 空串 = 还没有第一条用户消息，界面给默认名。
    pub title: String,
    pub created_at: u64,
    /// Unix 毫秒；列表按它倒序。
    pub updated_at: u64,
    pub running: bool,
}

/// `GET /api/boards/{boardId}/sessions` 的响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionList {
    /// 按 `updatedAt` 倒序。
    pub sessions: Vec<SessionMeta>,
    /// 这块板上次打开的会话；指向的会话被删时为空。
    #[serde(default)]
    pub active_session_id: Option<String>,
}

/// 快照里带回来的一条待审批（与 `approvalRequest` 事件同形）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PendingApprovalView {
    pub id: String,
    pub tool: String,
    pub action: String,
    pub detail: String,
}

/// `GET /api/boards/{boardId}/sessions/{sessionId}` 的响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub board_id: String,
    pub session_id: String,
    /// 空串 = 尚未自动命名。
    pub title: String,
    /// 对话框标题用；板没了就是空串。
    pub board_name: String,
    pub entries: Vec<ChatEntry>,
    /// 现在有没有一轮在跑。
    pub running: bool,
    /// 对话被上限裁过时给一条分隔线提示，不静默。
    pub trimmed: bool,
    /// 访问级别；缺省按默认档解析（兼容旧服务端）。
    #[serde(default)]
    pub access: SessionAccess,
    /// 正在等回答的逐步审批（刷新/重开面板后从快照恢复）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_approval: Option<PendingApprovalView>,
}

/// 一块板的 Agent 人格。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BoardAgentPersona {
    /// 空串 = 用默认 Agent 名。
    #[serde(default)]
    pub name: String,
    /// 拼进这块板的 system prompt；有长度上限。
    #[serde(default)]
    pub instructions: String,
}

/// 一块板的 Agent 配置（`agents/<board-id>.json` 的 wire 形状）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BoardAgentConfig {
    pub board_id: String,
    #[serde(default)]
    pub persona: BoardAgentPersona,
    /// 这块板上次打开的会话。
    #[serde(default)]
    pub active_session_id: Option<String>,
    #[serde(default)]
    pub updated_at: u64,
}

/// `PUT /api/boards/{boardId}/agent` 的局部更新体：省略的字段保持不变；
/// `activeSessionId` 的删除用 `DELETE sessions/{id}` 完成，不在这里清空。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BoardAgentUpdate {
    /// 省略 = 不改。
    #[serde(default)]
    pub persona: Option<BoardAgentPersona>,
    /// 省略 = 不改。
    #[serde(default)]
    pub active_session_id: Option<String>,
}

/// `POST /api/boards/{boardId}/sessions` 的请求体。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionCreateBody {
    /// 省略 = 空标题，第一条用户消息自动命名。
    #[serde(default)]
    pub title: Option<String>,
}

/// `PATCH /api/boards/{boardId}/sessions/{sessionId}` 的请求体。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRenameBody {
    /// 空串允许（界面可回退到默认名）。
    pub title: String,
}

/// 这段会话的访问级别（会话级，不是全局设置）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SessionAccess {
    /// 只读：写/删工具不可见。
    ReadOnly,
    /// 可写可删，每个写/删都要用户允许（默认）。
    #[default]
    WorkspaceWrite,
    /// 可写可删，不再询问。
    FullAccess,
}

impl SessionAccess {
    pub fn allows_write(self) -> bool {
        !matches!(self, Self::ReadOnly)
    }

    pub fn asks_each_step(self) -> bool {
        matches!(self, Self::WorkspaceWrite)
    }
}

/// `PUT /api/boards/{boardId}/sessions/{sessionId}/access` 的请求体。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SessionAccessBody {
    pub access: SessionAccess,
}

/// 用户对一次审批的回答。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ApprovalDecision {
    /// 这一次允许。
    Allow,
    /// 这一次拒绝（wire 名仍是 `skip`）。
    Skip,
}

impl ApprovalDecision {
    /// wire 上的短码（`ApprovalResolved` 也用它）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Skip => "skip",
        }
    }
}

/// `POST /api/boards/{boardId}/sessions/{sessionId}/approval` 的请求体。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalResponseBody {
    /// 服务端在 `ApprovalRequest` 里给的 id。
    pub id: String,
    /// 允许或拒绝。
    pub decision: ApprovalDecision,
}

/// `POST /api/boards/{boardId}/sessions/{sessionId}/messages` 的请求体。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSendBody {
    pub text: String,
    /// 用户主动选中的技能（可选；正文预加载进系统提示）。
    #[serde(default)]
    pub skill: Option<String>,
}
