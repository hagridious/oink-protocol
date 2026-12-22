//! Agent 模型连接配置（`llm.json`）的形状与默认值。

use serde::{Deserialize, Serialize};

/// **模型协议**（规格 `docs/features/27` §4.1，机制 `docs/notes/agent-runtime.md §3.1`）。
///
/// **叫 `Protocol` 而不是 `Provider`**：它指**报文的形状**（`openai` = Chat Completions、`anthropic` = Messages），**不是"哪家服务商"**：同一家可同时提供两种形状（靠路径区分），"哪家"是 `baseUrl` 的事。用 `Provider` 会把这三件事混成一件（同类实现里 `provider` 还另指"给连接起的名字"，见 `docs/notes/web-search.md §3.0`）。**界面上写着「API protocol」**。
///
/// v1 **只做两个**，两者**语义完全一样**（工具调用 / 回结果 / 流式），差别全在**装配**：内部统一形状**以 MCP 为准**（`{name, description, input_schema}`），因为 **Anthropic 的 `input_schema` 与 MCP 的 `inputSchema` 同形**；往 OpenAI 时才包一层 `function` + 改名 `parameters`，翻译代码因此只有一处。
/// - `chatPath` 见 `oink-core/src/server/llm/config.rs` 的 `chat_path`（不在这里写死，免得与拼接规则分家）。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LlmProtocol {
    /// OpenAI 兼容（DeepSeek / Moonshot / Qwen / Ollama / LM Studio / OpenRouter / vLLM…）。
    /// **事实标准**，所以是默认。
    #[default]
    OpenAi,
    /// Anthropic Messages（`x-api-key` + `anthropic-version` 头；顶层 `system`；`max_tokens` 必填）。
    Anthropic,
}

/// **`llm.json` 的形状**（`docs/contract/api/` 是契约的权威，这里是唯一定义）。
/// `llm.json` 的密钥只给本地设置页回填密码框；`GET /api/agent/model` 返回 `ConfigView`（含明文 `apiKey`），不进导出/日志。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LlmConfig {
    /// 哪个**协议**（缺省 = OpenAI 兼容）：指**报文的形状**，不是"哪家服务商"（`docs/notes/web-search.md §3.0.1`）。**没有旧名兼容**：这份配置随 Agent 一起引入。
    #[serde(default)]
    pub protocol: LlmProtocol,
    /// 服务地址（**用户自己填**：我们不替用户选服务商）。允许带 `/v1`，也允许不带；
    /// 拼接规则 = 去掉尾部斜杠后拼路径（`oink-core/src/server/llm/config.rs` 的 `endpoint_for`）。
    #[serde(default)]
    pub base_url: String,
    /// 模型名（用户填；设置页可从 `GET {baseUrl}/models` 拉候选，但**候选只是便利**）。
    #[serde(default)]
    pub model: String,
    /// API Key。**只进不出**（写路径的三种语义见 `ConfigUpdate`）。
    #[serde(default)]
    pub api_key: String,
    /// 采样温度（默认 0.3：整理类任务要的是稳定，不是创意）。
    #[serde(default = "default_temperature")]
    pub temperature: f64,
    /// **单次输出上限**（请求里的 `max_tokens`；Anthropic 的顶层 `max_tokens` 是必填字段）。
    ///
    /// **必须能设**：写死 4096 时推理型模型会先把预算烧在 thinking 上，于是"一个字都没说出来"。别名 `maxTokens` 仍可读（`alias`）。
    #[serde(default = "default_max_output_tokens", alias = "maxTokens")]
    pub max_output_tokens: u32,
    /// **模型的上下文窗口**（token 数）：它决定**我们送多少历史**（`oink-core/src/server/llm/config.rs` 的 `context_byte_budget`），不是请求参数：两个方言都没有"把窗口告诉服务商"这个字段。
    ///
    /// 缺省 1M。**窗口越小的模型越要靠它**：固定 40 条 / 64 KiB 与模型真实容量无关（1M 的模型被饿着，小窗口的可能被撑爆）。
    #[serde(default = "default_context_window")]
    pub context_window: u32,
    /// **联网搜索的透传档**（规格 `features/29`，机制 `docs/notes/web-search.md §3`）。
    ///
    /// 缺键 = `auto`。它与插件开关**是两件事**：插件开关管"这个能力有没有"，这一档管"这一轮的请求要不要带上服务商的服务端搜索"（用户可能留着能力，但这一轮不想带上：比如它按次计费、或会把请求路由到另一个模型）。
    #[serde(default)]
    pub search: LlmSearchMode,
    /// **搜索专用端点**（可选；空 = 与对话共用 `baseUrl`）。
    ///
    /// **为什么需要它**（`docs/notes/web-search.md §3.1` 的真端点实测）：能跑服务端搜索的是 **Anthropic 兼容**那一侧，而 OpenAI 兼容的 `chat/completions` 只会把搜索声明当**函数**调回来；"对话走 OpenAI 兼容、搜索走这家的 Anthropic 兼容地址"是**唯一不逼用户换掉对话端点**的解法。
    ///
    /// 填**基地址**（不带 `/messages`）：搜索那一趟打 `{searchBaseUrl}/v1/messages`，带 `/v1` 也认（`endpoint_for` 不重复拼）。
    #[serde(default)]
    pub search_base_url: String,
    /// **搜索自己的 API Key**（可选；空 = 与对话共用 `apiKey`）。
    ///
    /// 与 `search_base_url` 一起决定"搜索走哪条连接"：两者都空 → 聊天连接（零配置路径）；两者都有 → 独立的 Anthropic Messages 连接（固定 Anthropic 协议、复用聊天模型）；只填一个 → **也回退到聊天连接**（另一项由聊天配置补齐）。
    ///
    /// **只进不出**：写路径空串 = 保留已存的值，GET 只回"配没配"。
    #[serde(default)]
    pub search_api_key: String,
}

/// 密钥提示保留的尾字符数（`sk-…cdef`）。4 位够用户认出"是我那把"，又不足以做任何事。
const KEY_HINT_TAIL: usize = 4;

impl LlmConfig {
    /// 有没有可用的密钥（判定「配好了没」的**唯一**口径）。
    pub fn configured(&self) -> bool {
        !self.api_key.trim().is_empty() && !self.base_url.trim().is_empty() && !self.model.trim().is_empty()
    }

    /// 给界面看的**打码提示**（`sk-…cdef`）：短密钥整体打码，空密钥回空串。
    ///
    /// 只用**尾**字符：前缀往往是 `sk-`/`sk-ant-` 这类人人相同的部分，露出来没有信息量。
    pub fn key_hint(&self) -> String {
        let key = self.api_key.trim();
        if key.is_empty() {
            return String::new();
        }
        let tail: String = key
            .chars()
            .rev()
            .take(KEY_HINT_TAIL)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if key.chars().count() <= KEY_HINT_TAIL {
            // 太短：整条都算提示（反正它不可能是一把真密钥）。
            return tail;
        }
        format!("…{tail}")
    }
}

impl Default for LlmConfig {
    /// 默认：**OpenAI 兼容方言**、空连接（没配就是没配，不发请求）、温度 0.3、输出上限 256K。
    ///
    /// `base_url` 空**不等于**"有个默认地址"：我们**不替用户选服务商**（那是产品立场，`features/25`
    /// 的「不做局域网」同一类取舍）。界面上给的是**占位提示**，不是默认值。
    fn default() -> Self {
        Self {
            protocol: LlmProtocol::default(),
            base_url: String::new(),
            model: String::new(),
            api_key: String::new(),
            temperature: 0.3,
            max_output_tokens: 256 * 1024,
            context_window: 1_000_000,
            search: LlmSearchMode::Auto,
            search_base_url: String::new(),
            search_api_key: String::new(),
        }
    }
}

/// **联网搜索的透传档**（`docs/notes/web-search.md §3`）。
///
/// **只有两档可用，第三档是给"搜索专用模型"留的位置**（要额外维护"哪些模型适合搜索"，spec 已把它推后：`features/29` §7）。写全枚举，是为了让"加一档"不破坏 wire 契约。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LlmSearchMode {
    /// **默认**：方言支持带就带（`anthropic` 是官方标准；`openai` 兼容那一侧带了试，
    /// 不认就回一条可行动的话，`docs/notes/web-search.md §3` 的定论）。
    #[default]
    Auto,
    /// **不带上**：Plugins 页已无此开关；仅作为旧 `llm.json` 的兼容值保留，
    /// 搜索能力不会再因它而硬失败。
    Off,
    /// **保留值：用搜索专用模型**（与对话模型分开）。**v1 不实现**。
    ///
    /// **为什么留着而不是删掉**：这个字段在**用户能手改的** `llm.json` 里，删掉枚举变体意味着"手改过 `only` 的文件下次读取直接解析失败"，比"多一个暂时等同 `auto` 的值"糟得多。所以它**可解析、行为等同 `auto`**（服务端读配置时可自行记一条 warning，见 `docs/notes/web-search.md §3`）。
    #[serde(alias = "search-only")]
    Only,
}

impl LlmSearchMode {
    /// wire 上的取值（`auto` / `off` / `only`）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Off => "off",
            Self::Only => "only",
        }
    }

    /// 解析一个取值（`None` = 不认识）。
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "off" => Some(Self::Off),
            "only" => Some(Self::Only),
            _ => None,
        }
    }

    /// **这一轮该不该在请求里带服务端搜索声明**（`docs/notes/web-search.md §3` 的判据：只剩两样本地信息）。
    pub fn passes_through(self) -> bool {
        !matches!(self, Self::Off)
    }
}

/// 见 [`LlmConfig::temperature`]。
fn default_temperature() -> f64 {
    0.3
}

/// 见 [`LlmConfig::max_output_tokens`]。**256K**（给推理型模型留足 thinking 的余量）。
fn default_max_output_tokens() -> u32 {
    256 * 1024
}

/// 见 [`LlmConfig::context_window`]。**1M = 1 000 000**（十进制）：设置页那个框写的就是 `1M`（`oink-canvas/ui/src/tokens.rs` 的 `format_token_count`），若按 1024² 存成 1 048 576，界面显示成 `1048576`，与用户写的不一致。
fn default_context_window() -> u32 {
    1_000_000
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
    fn llm_config_defaults_aliases_and_unknown_fields() {
        let cfg = LlmConfig::default();
        assert_eq!(cfg.protocol, LlmProtocol::OpenAi);
        assert_eq!(cfg.max_output_tokens, 256 * 1024);
        assert_eq!(cfg.context_window, 1_000_000);
        assert_eq!(cfg.search, LlmSearchMode::Auto);
        assert!(!cfg.configured());

        let parsed: LlmConfig =
            serde_json::from_value(serde_json::json!({ "maxTokens": 8192, "search": "search-only" })).unwrap();
        assert_eq!(parsed.max_output_tokens, 8192);
        assert_eq!(parsed.search, LlmSearchMode::Only);
        assert!(serde_json::from_value::<LlmConfig>(serde_json::json!({ "nope": 1 })).is_err());

        assert_eq!(LlmSearchMode::parse("off"), Some(LlmSearchMode::Off));
        assert!(!LlmSearchMode::Off.passes_through());
    }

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
