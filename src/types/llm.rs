//! Agent 模型连接配置（`llm.json`）的形状与默认值。

use serde::{Deserialize, Serialize};

/// 模型协议 = 报文形状（`openai` = Chat Completions、`anthropic` = Messages），不是服务商；界面写「API protocol」。
/// 内部统一形状以 MCP 为准（Anthropic 的 `input_schema` 与 MCP 的 `inputSchema` 同形），往 OpenAI 时才包一层
/// `function` + `parameters`。`chatPath` 在 `oink-core/src/server/llm/config.rs` 的 `chat_path`。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LlmProtocol {
    /// OpenAI 兼容（事实标准，默认）。
    #[default]
    OpenAi,
    /// Anthropic Messages（`x-api-key` + `anthropic-version` 头；顶层 `system`；`max_tokens` 必填）。
    Anthropic,
}

/// `llm.json` 的形状。密钥只给本地设置页回填密码框；`GET /api/agent/model` 返回含明文 `apiKey` 的 `ConfigView`，
/// 不进导出/日志。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LlmConfig {
    /// 缺省 = OpenAI 兼容；没有旧名兼容。
    #[serde(default)]
    pub protocol: LlmProtocol,
    /// 服务地址（用户自己填；允许带 `/v1` 也允许不带）；拼接见 `oink-core/src/server/llm/config.rs` 的 `endpoint_for`。
    #[serde(default)]
    pub base_url: String,
    /// 模型名；设置页可从 `GET {baseUrl}/models` 拉候选（只是便利）。
    #[serde(default)]
    pub model: String,
    /// API Key，只进不出（写语义见 [`LlmConfigUpdate`]）。
    #[serde(default)]
    pub api_key: String,
    /// 默认 0.3（整理类任务要稳定）。
    #[serde(default = "default_temperature")]
    pub temperature: f64,
    /// 单次输出上限（请求里的 `max_tokens`；Anthropic 顶层必填）；固定值会让推理型模型把预算烧在 thinking 上。
    /// 别名 `maxTokens` 仍可读。
    #[serde(default = "default_max_output_tokens", alias = "maxTokens")]
    pub max_output_tokens: u32,
    /// 模型上下文窗口（token）：决定送多少历史（`oink-core/src/server/llm/config.rs` 的 `context_byte_budget`），不是请求参数。
    /// 缺省 1M；固定条数/字节数无法适配大小窗口。
    #[serde(default = "default_context_window")]
    pub context_window: u32,
    /// 联网搜索透传档，缺键 = `auto`。与插件开关是两件事：插件开关管能力有没有，这一档管这一轮请求要不要带服务端搜索。
    #[serde(default)]
    pub search: LlmSearchMode,
    /// 搜索专用端点（可选；空 = 与对话共用 `baseUrl`）。填基地址（不带 `/messages`）：
    /// 搜索那一趟打 `{searchBaseUrl}/v1/messages`，带 `/v1` 也认。OpenAI 兼容的 chat/completions 会把搜索声明当函数调回来。
    #[serde(default)]
    pub search_base_url: String,
    /// 搜索自己的 API Key（可选；空 = 共用 `apiKey`）。与 `search_base_url` 都空 → 聊天连接；两者都有 → 独立的
    /// Anthropic Messages 连接；只填一个 → 回退聊天连接。只进不出：写空串 = 保留，GET 只回配没配。
    #[serde(default)]
    pub search_api_key: String,
}

/// 密钥提示保留的尾字符数（`sk-…cdef`）：够认出是哪把，不足以做任何事。
const KEY_HINT_TAIL: usize = 4;

impl LlmConfig {
    /// 判定「配好了没」的唯一口径。
    pub fn configured(&self) -> bool {
        !self.api_key.trim().is_empty() && !self.base_url.trim().is_empty() && !self.model.trim().is_empty()
    }

    /// 给界面看的打码提示（`sk-…cdef`）；只用尾字符（前缀人人相同），短密钥整体打码。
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
            // 太短：整条都算提示。
            return tail;
        }
        format!("…{tail}")
    }
}

impl Default for LlmConfig {
    /// 默认：OpenAI 兼容、空连接（没配就是没配）、温度 0.3、输出上限 256K。
    /// `base_url` 空不等于有默认地址：不替用户选服务商，界面只给占位提示。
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

/// 联网搜索的透传档。`off` 与 `only` 只是兼容保留，实际只有 `auto` 生效。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LlmSearchMode {
    /// 方言支持带就带（`anthropic` 官方标准；`openai` 兼容侧带了试，不认就回一条可行动的话）。
    #[default]
    Auto,
    /// 不带上；作为旧 `llm.json` 的兼容值保留。
    Off,
    /// 保留值（用搜索专用模型）；v1 不实现，可解析且行为等同 `auto`，免得手改过的 `llm.json` 解析失败。
    #[serde(alias = "search-only")]
    Only,
}

impl LlmSearchMode {
    /// wire 取值：`auto` / `off` / `only`。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Off => "off",
            Self::Only => "only",
        }
    }

    /// `None` = 不认识。
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "off" => Some(Self::Off),
            "only" => Some(Self::Only),
            _ => None,
        }
    }

    /// 这一轮该不该在请求里带服务端搜索声明。
    pub fn passes_through(self) -> bool {
        !matches!(self, Self::Off)
    }
}

/// [`LlmConfig::temperature`] 的默认值。
fn default_temperature() -> f64 {
    0.3
}

/// [`LlmConfig::max_output_tokens`] 的默认值 256K（给推理型模型留 thinking 余量）。
fn default_max_output_tokens() -> u32 {
    256 * 1024
}

/// [`LlmConfig::context_window`] 的默认值 1M = 1 000 000（十进制）：设置页写 `1M`
/// （`oink-canvas/ui/src/tokens.rs` 的 `format_token_count`），按 1024² 存会显示成 `1048576`。
fn default_context_window() -> u32 {
    1_000_000
}

/// `POST /api/agent/model/test` 的请求体（可选）：带上表单里还没保存的那一套去测。
/// 省略的字段用已保存的值，`apiKey` 留空 = 用已保存的那把（`oink-core/src/server/llm/config.rs` 的 `merge_for_test`）。
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TestConfigBody {
    /// wire 键 = `protocol`；旧键 `provider` 不再识别。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<LlmProtocol>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// 空/省略 = 用已保存的那把。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// 旧键 `maxTokens` 仍可读。
    #[serde(default, alias = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u32>,
}

/// `GET` / `PUT /api/agent/model` 的响应（`llm.json` 的界面视图）。`apiKey` 明文只发往本机回环设置页，
/// 不落浏览器存储、不进日志、不导出、不回给 MCP 客户端；`llm_path` 由服务端填。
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
    /// 未配置 = 空串。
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
    /// 搜索实际会打的地址（`None` = 缺 key 或缺地址）。
    #[serde(default)]
    pub search_endpoint: Option<String>,
    /// 地址 + 模型 + 密钥是否齐全。
    #[serde(default)]
    pub ready: bool,
    /// `<数据目录>/llm.json` 的绝对路径。
    #[serde(default)]
    pub llm_path: String,
}

/// `PUT /api/agent/model` 的局部更新：缺失 = 不改；`apiKey` / `searchApiKey` 的 `""` = 保留已存值
/// （清空只能编辑 `llm.json`）；`searchBaseUrl` 的 `""` = 清空覆盖；未知字段 400。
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
