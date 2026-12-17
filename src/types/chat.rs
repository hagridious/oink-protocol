//! **Agent 会话的 wire 形状**（`EVENT_SESSION` 的载荷与 `/api/boards/*/sessions/*`、`/api/agent/model` 的请求/响应）。
//!
//! 从 `src/types.rs` 拆出来（约束 18：单文件 ≤ 2000 行）。**它仍然是 contract 的家**：
//! 事件名常量在 `types/events.rs` 的 `EVENT_*` 那一组里，这里只放"载荷长什么样"。
//! 机制见 `docs/notes/agent-runtime.md §4/§9`，规格见 `docs/features/27 §6/§7`。

use serde::{Deserialize, Serialize};

use super::{LlmProtocol, LlmSearchMode};

// ---------------------------------------------------------------- Agent 的对话框（流）

/// **会话流里的一条事件**（`EVENT_SESSION` 的载荷；规格 `features/27 §3.2`）。
///
/// 一条 SSE 事件名 + 一个带标签的载荷，理由见 [`crate::types::EVENT_SESSION`]。
/// **`boardId` 永远在**：前端按它把事件归到哪块板的对话框（切板不串台）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", rename_all_fields = "camelCase")]
pub enum ChatEvent {
    /// 这一轮开始了（前端据此进入运行态）。
    Started {
        board_id: String,
        /// 哪个会话（一块板可以有多个）。
        session_id: String,
        /// 用户这一次说的话（原文回显：前端乐观渲染过，但**以服务端这份为准**，
        /// 免得两条路各写一份）。
        text: String,
    },
    /// Agent 的文字**增量**（只带增量，拼接是前端的事）。
    Delta {
        board_id: String,
        /// 哪个会话。
        session_id: String,
        /// 增量文本。
        text: String,
    },
    /// 一次工具调用的**开始**（前端在时间线上插一条"正在…"）。
    ToolStart {
        board_id: String,
        /// 哪个会话。
        session_id: String,
        /// 工具名（**界面不显示**，只用来把开始/结束配对；显示的是分组的人话）。
        tool: String,
        /// 工具分组：`read` / `write` / `delete`（前端据此说人话）。
        action: String,
        /// **这次碰的是谁**（卡片/画板的名字或数量兜底；空串 = 说不出具体是谁）。
        /// 与 `ChatToolNote.detail` 同一份口径，完成事件带上它，前端就不必自己去查库。
        detail: String,
    },
    /// 一次工具调用的**结束**（无论成功还是工具执行错误都要发，否则"正在…"会一直转）。
    ToolEnd {
        board_id: String,
        /// 哪个会话。
        session_id: String,
        tool: String,
        /// 工具分组。
        action: String,
        /// 碰的是谁（同 [`ChatEvent::ToolStart`]）。
        detail: String,
        /// 工具自己说它失败了（与"协议错误"分开）。
        is_error: bool,
    },
    /// 这一轮**正常结束**（前端把运行态收掉）。
    Finished {
        board_id: String,
        /// 哪个会话。
        session_id: String,
        /// 为什么停：`stop`（模型说完了）/ `tool_limit`（到轮数上限）/ `cancelled`（用户点了停止）。
        reason: String,
        /// 这一轮消耗的 token（供应商报了就带）。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        usage: Option<ChatUsage>,
    },
    /// 逐步档：一次写/删在等用户回答。
    ApprovalRequest {
        board_id: String,
        /// 哪个会话。
        session_id: String,
        /// 回答时原样带回。
        id: String,
        /// 工具名（界面不显示，只用来配对）。
        tool: String,
        /// 读 / 写 / 删。
        action: String,
        /// 碰的是谁。
        detail: String,
    },
    /// 这次审批已经有答案了（`allow` / `skip` / `cancelled`）。
    ApprovalResolved {
        board_id: String,
        /// 哪个会话。
        session_id: String,
        /// 与请求同一个 id。
        id: String,
        /// 结果短码。
        decision: String,
    },
    /// 这一轮**失败**：`code` 给前端判类，`message` 是**人话**（可含服务商原话）。
    Failed {
        board_id: String,
        /// 哪个会话。
        session_id: String,
        /// 机器可判的短码（见 [`chat_error`]）。
        code: String,
        /// 给用户看的话。
        message: String,
    },
}

/// 一轮的 token 用量（两个方言归一后的形状）。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChatUsage {
    /// 输入 token。
    pub prompt: u64,
    /// 输出 token。
    pub completion: u64,
}

/// 对话框失败的**短码**（前端按它决定"要不要给设置页的链接"）。
///
/// 与 `share_error` / `tool_error` 同一口径：字符串常量集中在这里，闸门 `check-id-namespaces`
/// 会把散落的字面量挡下来。
pub mod chat_error {
    /// 模型连接没配好（缺地址/模型/密钥）→ 前端给"去设置"的入口。
    pub const NOT_CONFIGURED: &str = "NOT_CONFIGURED";
    /// 总开关关着（AI 不能动画布）→ 前端给"去开总开关"的入口。
    pub const AGENT_DISABLED: &str = "AGENT_DISABLED";
    /// 连不上模型服务（DNS/超时/网络）。
    pub const UNREACHABLE: &str = "UNREACHABLE";
    /// 服务商拒了（401/404/429/5xx），原话在 message 里。
    pub const REJECTED: &str = "REJECTED";
    /// 流读坏了。
    pub const STREAM: &str = "STREAM";
    /// 到轮次上限（不是错误，但要说清楚为什么停在这儿）。
    pub const STEP_LIMIT: &str = "STEP_LIMIT";
    /// **输出 token 预算在"说"之前就烧光了**（推理型模型先把 `maxTokens` 全花在
    /// thinking 上，正文一个字没写）。给用户的话里要说清"调 `maxTokens`"。
    pub const TOKEN_BUDGET: &str = "TOKEN_BUDGET";
    /// 同一块板已经有一轮在跑。
    pub const BUSY: &str = "BUSY";
    /// 没有这条待审批（已经回答过、或被停止/回收）。
    pub const NO_APPROVAL: &str = "NO_APPROVAL";
    /// 会话不存在（被回收/重启过）。
    pub const NO_SESSION: &str = "NO_SESSION";

    /// 全部短码（自带一份清单：前端与单测都用它，别在两处各列一遍）。
    pub const ALL: [&str; 10] = [
        NOT_CONFIGURED,
        AGENT_DISABLED,
        UNREACHABLE,
        REJECTED,
        STREAM,
        STEP_LIMIT,
        TOKEN_BUDGET,
        BUSY,
        NO_SESSION,
        NO_APPROVAL,
    ];
}

/// **对话框里的一条记录**（界面渲染用；与送模型的 `Message` 分开，两条东西的寿命不同）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatEntry {
    /// **单调递增的序号**（这块板的第几条）：界面用 `?after=<seq>` 只拉新的那几条
    ///"流式"在浏览器侧的实现方式（机制 `docs/notes/agent-runtime.md §9`）。
    #[serde(default)]
    pub seq: u64,
    /// 谁说的：`user` / `agent` / `system`（`system` 用来渲染"上下文被裁过"这类提示）。
    pub role: String,
    /// 文本。
    pub text: String,
    /// 这条记录带的工具时间线（只有 agent 的消息会有）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ChatToolNote>,
    /// 这一条之后**还在跑**吗（前端据此决定要不要继续拉、要不要显示"正在想…"）。
    #[serde(default)]
    pub running: bool,
    /// **这一条是什么时候说的**（Unix 毫秒；界面在发言气泡下面显示时间）。
    ///
    /// 由服务端在入列时盖一次（`Session::push_entry`），所以**客户端不猜时间**、也不会因为
    /// 轮询延迟而漂。`#[serde(default)]` = 0：老客户端/老记录读到没有它的 JSON 也能解析，
    /// 界面按"没时间就不显示"处理（**契约只加不减**，约束 16）。
    #[serde(default)]
    pub ts: u64,
}

/// 时间线上的一条工具记录（**给用户看的是人话**，不含工具名与 JSON，`docs/contract/ui/wording.md`）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatToolNote {
    /// 工具分组：`read` / `write` / `delete` / `annotate`。
    pub action: String,
    /// **这次调用碰的是谁**，卡片/画板的**名字**（服务端在声明调用时就算好，见
    /// `oink-core/src/server/agent/loop.rs` 的 `tool_detail`；取不到名字时是数量兜底，如「3 张卡片」）。
    ///
    /// 为什么要它：光有分组与计数，用户看完不知道 agent 到底动了什么，那正是"可见性是本体"
    /// 要回答的问题。**空串 = 老会话没有这个字段**：前端退回"动作 + 计数"的兜底口径。
    #[serde(default)]
    pub detail: String,
    /// 是不是失败了。
    pub is_error: bool,
}

/// `GET /api/boards/{boardId}/sessions` 里的一项（列表足够渲染会话切换器，不含正文）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionMeta {
    /// 会话 id（路径与文件名都用它；标题可变，id 不变）。
    pub id: String,
    /// 显示标题；空串 = 还没有第一条用户消息，界面自己给默认名。
    pub title: String,
    /// 创建时间（Unix 毫秒）。
    pub created_at: u64,
    /// 最后更新时间（Unix 毫秒，列表按它倒序）。
    pub updated_at: u64,
    /// 这个会话现在有轮次在跑吗。
    pub running: bool,
}

/// `GET /api/boards/{boardId}/sessions` 的响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionList {
    /// 按 `updatedAt` 倒序。
    pub sessions: Vec<SessionMeta>,
    /// 这块板上次打开的会话（可能为空；指向的会话被删时也为空）。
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

/// `GET /api/boards/{boardId}/sessions/{sessionId}` 的响应（**刷新后对话框不空**的那一半）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    /// 哪块板。
    pub board_id: String,
    /// 哪个会话。
    pub session_id: String,
    /// 会话标题（空串 = 尚未自动命名）。
    pub title: String,
    /// 这块板的名字（对话框标题用；板没了就是空串）。
    pub board_name: String,
    /// 完整的对话记录。
    pub entries: Vec<ChatEntry>,
    /// 现在有没有一轮在跑（前端据此把"停止"按钮亮起来）。
    pub running: bool,
    /// 界面上的对话有没有被上限裁过（真裁过时给一条分隔线提示，**不静默**）。
    pub trimmed: bool,
    /// 这段会话的访问级别（旧服务端没有这个字段时按默认档解析，避免打开面板直接报错）。
    #[serde(default)]
    pub access: SessionAccess,
    /// 正在等回答的逐步审批（刷新/重开面板后从快照恢复）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_approval: Option<PendingApprovalView>,
}

/// 一块板的 Agent 人格（board-level，不属于某一个 session）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BoardAgentPersona {
    /// 显示名；空串 = 用默认 Agent 名。
    #[serde(default)]
    pub name: String,
    /// 额外指令（会拼进这块板的 system prompt；有长度上限）。
    #[serde(default)]
    pub instructions: String,
}

/// 一块板的 Agent 配置（`agents/<board-id>.json` 的 wire 形状）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BoardAgentConfig {
    /// 哪块板。
    pub board_id: String,
    /// 这块板的人格。
    #[serde(default)]
    pub persona: BoardAgentPersona,
    /// 这块板上次打开的会话。
    #[serde(default)]
    pub active_session_id: Option<String>,
    /// 最后更新时间（Unix 毫秒）。
    #[serde(default)]
    pub updated_at: u64,
}

/// `PUT /api/boards/{boardId}/agent` 的局部更新体。
///
/// 省略的字段保持不变；`activeSessionId` 的删除用 `DELETE sessions/{id}` 完成，不在这里清空。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BoardAgentUpdate {
    /// 新的人格；省略 = 不改。
    #[serde(default)]
    pub persona: Option<BoardAgentPersona>,
    /// 当前打开的会话；省略 = 不改。
    #[serde(default)]
    pub active_session_id: Option<String>,
}

/// `POST /api/boards/{boardId}/sessions` 的请求体。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionCreateBody {
    /// 可选初始标题；省略 = 空标题，第一条用户消息自动命名。
    #[serde(default)]
    pub title: Option<String>,
}

/// `PATCH /api/boards/{boardId}/sessions/{sessionId}` 的请求体。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRenameBody {
    /// 新标题；空串允许（界面可回退到默认名）。
    pub title: String,
}

/// 这段会话的访问级别（**会话级**，不是全局设置）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SessionAccess {
    /// 只读：写/删工具不可见。
    ReadOnly,
    /// 可写可删，但每个写/删都要用户允许（默认）。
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
    /// 用户说的话。
    pub text: String,
    /// 这一轮用户主动选中的技能（可选；技能正文会预加载进系统提示）。
    #[serde(default)]
    pub skill: Option<String>,
}

/// `POST /api/agent/model/test` 的请求体（**可选**）：带上表单里还没保存的那一套去测。
///
/// 字段与 `llm.json` 同名同形；**省略的字段用已保存的值**，`apiKey` 留空 = 用已保存的那把
/// （界面拿不到明文，空只能这么解释）。见 `oink-core/src/server/llm/config.rs` 的 `merge_for_test`。
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TestConfigBody {
    /// 协议（`openai` / `anthropic`）。**wire 键 = `protocol`**；旧键 `provider` 不再识别（见 `LlmConfig::protocol`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<LlmProtocol>,
    /// 服务地址。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// 模型名。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// 密钥（空/省略 = 用已保存的那把）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    /// 温度。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// 输出上限（旧键 `maxTokens` 仍可读）。
    #[serde(default, alias = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
    /// 上下文窗口（token）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u32>,
}

/// `GET /api/agent/model` / `PUT /api/agent/model` 的响应（`llm.json` 的界面视图）。
///
/// **密钥口径**：只发往本机回环上的设置页；`apiKey` 是明文（输入框直接拿它当值，`type="password"`）。
/// 不落浏览器存储、不进日志、不导出、不回给 MCP 客户端。`llm_path` 由服务端填（数据目录可配）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LlmConfigView {
    #[serde(default)]
    pub protocol: LlmProtocol,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub key_configured: bool,
    /// 明文密钥（未配置 = 空串）；只给本机设置页回填。
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub temperature: f64,
    #[serde(default)]
    pub max_output_tokens: u32,
    #[serde(default)]
    pub context_window: u32,
    #[serde(default)]
    pub search: LlmSearchMode,
    #[serde(default)]
    pub search_base_url: String,
    #[serde(default)]
    pub search_key_configured: bool,
    /// 搜索这一趟**实际**会打哪个地址（`None` = 现在打不了：缺 key 或缺地址）。
    #[serde(default)]
    pub search_endpoint: Option<String>,
    /// 地址 + 模型 + 密钥三样齐了吗（界面据此判断能否发送）。
    #[serde(default)]
    pub ready: bool,
    /// `<数据目录>/llm.json` 的绝对路径。
    #[serde(default)]
    pub llm_path: String,
}

/// `PUT /api/agent/model` 的**局部更新**（`llm.json` 的合并语义）。
///
/// 缺失 = 不改；`apiKey` / `searchApiKey` 的 `""` = 保留已存值（清空只能编辑 `llm.json`）；
/// `searchBaseUrl` 的 `""` = 清空覆盖。未知字段 400（`deny_unknown_fields`）。
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LlmConfigUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<LlmProtocol>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// 缺失 = 不改；`""` = 保留；有值 = 替换。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(default, alias = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<LlmSearchMode>,
    /// 缺失 = 不改；`""` = 清空覆盖；有值 = 替换。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_base_url: Option<String>,
    /// 缺失 = 不改；`""` = 保留；有值 = 替换。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_api_key: Option<String>,
}

/// `POST /api/agent/model/test` 的响应：打通的方言、实际模型、耗时与结束原因。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LlmProbeOutcome {
    pub protocol: LlmProtocol,
    pub model: String,
    pub latency_ms: u64,
    pub stop_reason: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn llm_config_view_tolerates_missing_fields_and_round_trips() {
        let view: LlmConfigView =
            serde_json::from_value(serde_json::json!({ "protocol": "openai", "ready": true })).unwrap();
        assert_eq!(view.protocol, LlmProtocol::OpenAi);
        assert!(view.ready);
        assert_eq!(view.search, LlmSearchMode::Auto);
        assert!(view.llm_path.is_empty());

        let view = LlmConfigView {
            protocol: LlmProtocol::Anthropic,
            model: "claude".into(),
            api_key: "sk-test".into(),
            key_configured: true,
            ready: true,
            ..Default::default()
        };
        let wire = serde_json::to_value(&view).unwrap();
        assert_eq!(wire["protocol"], "anthropic");
        assert_eq!(wire["apiKey"], "sk-test");
        assert_eq!(serde_json::from_value::<LlmConfigView>(wire).unwrap(), view);
    }

    #[test]
    fn llm_config_update_omits_absent_fields_and_rejects_unknown_ones() {
        let update: LlmConfigUpdate = serde_json::from_str(r#"{"model":"m","maxTokens":8192}"#).unwrap();
        assert_eq!(update.model.as_deref(), Some("m"));
        assert_eq!(update.max_output_tokens, Some(8192));
        let wire = serde_json::to_value(&update).unwrap();
        assert!(wire.get("baseUrl").is_none());
        assert_eq!(wire["maxOutputTokens"], 8192);
        assert!(serde_json::from_str::<LlmConfigUpdate>(r#"{"api_key":"x"}"#).is_err());
        assert!(serde_json::from_str::<LlmConfigUpdate>(r#"{"nope":1}"#).is_err());
    }

    #[test]
    fn llm_probe_outcome_round_trips() {
        let outcome = LlmProbeOutcome {
            protocol: LlmProtocol::OpenAi,
            model: "m".into(),
            latency_ms: 12,
            stop_reason: "stop".into(),
        };
        let wire = serde_json::to_value(&outcome).unwrap();
        assert_eq!(wire["latencyMs"], 12);
        assert_eq!(serde_json::from_value::<LlmProbeOutcome>(wire).unwrap(), outcome);
    }
}
