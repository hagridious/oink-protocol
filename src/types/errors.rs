//! API 错误信封与通用 / 领域错误码（常量即 wire 字符串，只写一次）。
//!
//! 扩展端点错误码是 `oink-extensions/docs/runtime.md §8.1` 的 Rust 镜像；消费方按常量匹配。

use serde::{Deserialize, Serialize};

/// 统一 API 错误信封 `{"error":{"code","message"}}`（`oinkd`、canvas host 共用）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ApiErrorEnvelope {
    pub error: ApiErrorBody,
}

/// 错误体；缺字段按空串解析（旧/半截响应不因缺字段整段解析失败）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct ApiErrorBody {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub message: String,
}

/// **通用 REST 错误码**（`{"error":{"code"}}`）：HTTP 语义与跨端点复用的资产 / 抓取 / 品牌码。
///
/// 领域码（分享、MCP 工具、聊天、ops、扩展）住各自模块；消费方按常量匹配，不复制字面量。
pub mod api_error {
    /// 400：请求形状 / 参数不合法。
    pub const BAD_REQUEST: &str = "BAD_REQUEST";
    /// 404：资源不存在。
    pub const NOT_FOUND: &str = "NOT_FOUND";
    /// 409：唯一性 / 状态冲突。
    pub const CONFLICT: &str = "CONFLICT";
    /// 428：条件写缺 `If-Match`。
    pub const PRECONDITION_REQUIRED: &str = "PRECONDITION_REQUIRED";
    /// 412：条件写版本不匹配。
    pub const PRECONDITION_FAILED: &str = "PRECONDITION_FAILED";
    /// 409：资源仍被引用，不能删。
    pub const IN_USE: &str = "IN_USE";
    /// 413：请求体 / 上传内容超上限。
    pub const TOO_LARGE: &str = "TOO_LARGE";
    /// 400：`url` 不是合法 http(s) 地址。
    pub const BAD_URL: &str = "BAD_URL";
    /// 502：外联抓取失败 / 超时。
    pub const FETCH_FAILED: &str = "FETCH_FAILED";
    /// 400：Markdown 转换失败。
    pub const BAD_MARKDOWN: &str = "BAD_MARKDOWN";
    /// 400：内容 / 任务数据不合法。
    pub const BAD_CONTENT: &str = "BAD_CONTENT";
    /// 400：查询参数不合法。
    pub const INVALID_QUERY: &str = "INVALID_QUERY";
    /// 404：品牌图标源 / 图标不存在。
    pub const BRAND_NOT_FOUND: &str = "BRAND_NOT_FOUND";
    /// 422：recents 的 scope 不支持。
    pub const INVALID_RECENT_SCOPE: &str = "INVALID_RECENT_SCOPE";
    /// 422：recents 的值不可解析。
    pub const INVALID_RECENT_VALUE: &str = "INVALID_RECENT_VALUE";
    /// 503：写队列满，可重试。
    pub const DB_BUSY: &str = "DB_BUSY";
    /// 403：`Host` 不是本机回环 / 本服务端口。
    pub const BAD_HOST: &str = "BAD_HOST";
    /// 403：`Origin` 不是自己的来源。
    pub const BAD_ORIGIN: &str = "BAD_ORIGIN";
    /// 401：缺少或无效的令牌。
    pub const UNAUTHORIZED: &str = "UNAUTHORIZED";
    /// 405：该路径不支持此方法。
    pub const METHOD_NOT_ALLOWED: &str = "METHOD_NOT_ALLOWED";
    /// 500：服务端内部错误。
    pub const INTERNAL: &str = "INTERNAL";
}

/// 分享 / 导入的**错误码**（`{"error":{"code","message"}}` 的 `code`）：服务端产生、前端判定，**同一批字符串只能在这里写一次**。
/// 两端各写一份时改一边不会报错，只会静默退化成「通用失败」文案，或让"超限"失去可操作的解释。
pub mod share_error {
    /// 画板不存在 / 在回收站
    pub use super::api_error::NOT_FOUND;
    /// 合计超过上限（413）
    pub const TOO_LARGE: &str = "SHARE_TOO_LARGE";
    /// 超出结构化上限（板数 / 卡数，413）
    pub const LIMITS_EXCEEDED: &str = "SHARE_LIMITS_EXCEEDED";
    /// 容器格式不认识 / 解析失败
    pub const FORMAT_UNKNOWN: &str = "SHARE_FORMAT_UNKNOWN";
    /// 内容哈希对不上
    pub const ID_MISMATCH: &str = "SHARE_ID_MISMATCH";
    /// `boards[]` 的 ref / parent 不合法
    pub const BOARD_REF: &str = "SHARE_BOARD_REF";
    /// 解包安全白名单拦下（zip slip / 重复路径 / 非白名单条目）
    pub const UNSAFE_ENTRY: &str = "SHARE_UNSAFE_ENTRY";
    /// 服务端自身问题（500；复用通用码）
    pub use super::api_error::INTERNAL;
    /// 待确认的导入太多（429）：客户端映射成「先确认 / 放弃上一个」
    pub const TOO_MANY_PENDING: &str = "TOO_MANY_PENDING_IMPORTS";
    /// 连不上分享服务（503）：离线、DNS、TLS、超时
    pub const LINK_OFFLINE: &str = "SHARE_LINK_OFFLINE";
    /// 分享服务限流（429）
    pub const LINK_RATE_LIMITED: &str = "SHARE_LINK_RATE_LIMITED";
    /// 分享服务拒绝（502）：格式 / 额度 / 上游故障
    pub const LINK_REJECTED: &str = "SHARE_LINK_REJECTED";
}

/// **导出预览的告警码**（`ShareWarning.code`）：不阻断导出，只给用户提示。
pub mod share_warning {
    /// 合计接近上限（`near_limit_bytes`）。
    pub const NEAR_LIMIT: &str = "NEAR_LIMIT";
    /// 卡片里不安全的 URL 字段被剥掉。
    pub const URL_STRIPPED: &str = "URL_STRIPPED";
    /// 卡片/封面引用的本地附件缺失。
    pub const ASSET_MISSING: &str = "ASSET_MISSING";
    /// note 正文或 table 数据过大 / 不可分享。
    pub const TEXT_TOO_LARGE: &str = "TEXT_TOO_LARGE";
}

/// **扩展宿主端点错误码**（`/api/extensions/*` 的 `ExtErrorEnvelope.error.code`）。
///
/// 规范/运行时的权威清单在 `oink-extensions/docs/runtime.md §8.1`；本模块是 Rust 镜像，
/// core 扩展层与测试引用这里的常量。扩展 `kit.errorText` 的客户端标准码不在此列。
pub mod ext_error {
    /// 扩展未安装 / id 未知。
    pub const UNKNOWN_EXTENSION: &str = "UNKNOWN_EXTENSION";
    /// 扩展未声明 network 权限。
    pub const NETWORK_PERMISSION: &str = "NETWORK_PERMISSION";
    /// fetch URL 超过长度上限。
    pub const URL_TOO_LONG: &str = "URL_TOO_LONG";
    /// URL 不合法 / 无 host。
    pub const INVALID_URL: &str = "INVALID_URL";
    /// 只允许 https。
    pub const HTTPS_ONLY: &str = "HTTPS_ONLY";
    /// 只允许默认 443 端口。
    pub const PORT_NOT_ALLOWED: &str = "PORT_NOT_ALLOWED";
    /// URL 不允许携带用户名/密码。
    pub const URL_CREDENTIALS: &str = "URL_CREDENTIALS";
    /// host 不在 `outboundHosts` / 解析到非公网地址。
    pub const HOST_NOT_ALLOWED: &str = "HOST_NOT_ALLOWED";
    /// fetch 请求体超上限。
    pub const BODY_TOO_LARGE: &str = "BODY_TOO_LARGE";
    /// 无法创建 fetch 客户端。
    pub const FETCH_CLIENT: &str = "FETCH_CLIENT";
    /// 上游超时。
    pub const FETCH_TIMEOUT: &str = "FETCH_TIMEOUT";
    /// 上游连接/读取失败。
    pub const FETCH_UPSTREAM: &str = "FETCH_UPSTREAM";
    /// 上游响应体超上限。
    pub const RESPONSE_TOO_LARGE: &str = "RESPONSE_TOO_LARGE";
    /// 上游响应不是文本/JSON。
    pub const NON_TEXT_RESPONSE: &str = "NON_TEXT_RESPONSE";
    /// 扩展没有可写 settings。
    pub const SETTINGS_UNSUPPORTED: &str = "SETTINGS_UNSUPPORTED";
    /// settings 超过 64KiB。
    pub const SETTINGS_TOO_LARGE: &str = "SETTINGS_TOO_LARGE";
    /// settings 不符合 manifest `settings.schema`。
    pub const SETTINGS_INVALID: &str = "SETTINGS_INVALID";
    /// catalog 签名公钥未配置。
    pub const CATALOG_KEY_MISSING: &str = "CATALOG_KEY_MISSING";
    /// catalog 网络不可达。
    pub const CATALOG_OFFLINE: &str = "CATALOG_OFFLINE";
    /// catalog 上游返回非 2xx / 不可用。
    pub const CATALOG_UNAVAILABLE: &str = "CATALOG_UNAVAILABLE";
    /// catalog 格式/签名/读取失败。
    pub const CATALOG_INVALID: &str = "CATALOG_INVALID";
    /// 还没有可用 catalog / 本地 dev catalog 不存在。
    pub const CATALOG_MISSING: &str = "CATALOG_MISSING";
    /// 包下载网络失败。
    pub const PACKAGE_OFFLINE: &str = "PACKAGE_OFFLINE";
    /// 包格式/内容/读取失败。
    pub const PACKAGE_INVALID: &str = "PACKAGE_INVALID";
    /// 更新时声明的权限发生变化，需要重新确认。
    pub const PERMISSIONS_CHANGED: &str = "PERMISSIONS_CHANGED";
    /// 安装/写入/状态提交失败。
    pub const INSTALL_FAILED: &str = "INSTALL_FAILED";
    /// 宿主版本低于扩展要求。
    pub const HOST_TOO_OLD: &str = "HOST_TOO_OLD";
    /// 请求的扩展版本不存在。
    pub const UNKNOWN_VERSION: &str = "UNKNOWN_VERSION";
    /// 没有可回滚的上一版本。
    pub const ROLLBACK_UNAVAILABLE: &str = "ROLLBACK_UNAVAILABLE";
    /// poster 超过 1MiB。
    pub const PAYLOAD_TOO_LARGE: &str = "PAYLOAD_TOO_LARGE";
    /// poster 不是 PNG/SVG。
    pub const UNSUPPORTED_MEDIA_TYPE: &str = "UNSUPPORTED_MEDIA_TYPE";
}

/// **MCP 工具执行错误**的 `code`（`tools/call` 结果里 `structuredContent.error.code`）：**协议错误**走 JSON-RPC error，**执行错误**走 `isError: true` 的 result（MCP 规范「Error Handling」）。
///
/// 与 [`share_error`] 同理：这批串模型会读到、要能据此自纠，**只能在这里写一次**（闸门 `check-id-namespaces` 会挡下散落的字面量）。
pub mod tool_error {
    /// 一次调用影响的卡片数超过上限（规格 `features/25`：默认 100），模型据此自己拆小
    pub const LIMIT_EXCEEDED: &str = "AGENT_LIMIT_EXCEEDED";
    /// 没有"当前板"（用户从没打开过任何画板，且这次调用没给 `board_id`）
    pub const NO_BOARD: &str = "NO_BOARD";
    /// 参数形状不对（缺必填、类型不符、空数组…）
    pub const BAD_ARGUMENTS: &str = "BAD_ARGUMENTS";
    /// 不认识的卡片 kind
    pub const BAD_KIND: &str = "BAD_KIND";
    /// 目标不存在（卡 / 附件 / 画板）
    pub const NOT_FOUND: &str = "NOT_FOUND";
    /// `read_table` / `write_table` 指向的不是 Table 卡
    pub const NOT_A_TABLE: &str = "NOT_A_TABLE";
    /// 读库失败
    pub const DB: &str = "DB";
    /// 读写附件文件失败
    pub const IO: &str = "IO";
    /// 落库被写核心拒绝（几何/数据不合法、撞 id…），`message` 里带原始原因
    pub const WRITE: &str = "WRITE";
    /// **这一组被关掉了**（设置页的"只读 / 可写"开关，或脚本直接设的 `read`/`write`/`delete` 字段）：告诉模型"别再试，去让用户开"
    pub const DISABLED: &str = "DISABLED";
    /// **工具调用太频繁**（规范 Security Considerations 的 MUST「Rate limit tool invocations」）：
    /// 一次突发用完了配额 → 让模型按提示退避（`message` 里带"等多少毫秒"）
    pub const RATE_LIMITED: &str = "RATE_LIMITED";
    /// **条件写失败**（`write_table` 带了过期的 etag）：这份内容在别处被改过，
    /// 让模型重新读再写，别拿过期副本覆盖别人的改动。
    pub const PRECONDITION_FAILED: &str = "PRECONDITION_FAILED";
    /// **这个服务商/模型不支持联网搜索**（联网搜索插件；`docs/notes/web-search.md §7`）。
    ///
    /// 与 `SEARCH_FAILED` 分开是**刻意的**：这一档要模型"换做法"，那一档要它"可以重试"；混成一个码就分不清该换路还是该重试。
    pub const SEARCH_UNSUPPORTED: &str = "SEARCH_UNSUPPORTED";
    /// **搜索临时失败**（连不上 / 超时 / 被拒 / 响应读不动）：可以重试，不必换做法。
    pub const SEARCH_FAILED: &str = "SEARCH_FAILED";
    /// **动作执行失败**（插件 `invoke` 抛错 / 动作链断了）：动作没有完成。
    pub const ACTION_FAILED: &str = "ACTION_FAILED";
    /// **动作超时**（宿主 2s 没有拿到结果）：动作可能仍在跑，但调用方不等了。
    pub const ACTION_TIMEOUT: &str = "ACTION_TIMEOUT";
    /// **没有这个动作**（卡的类型不声明它 / 扩展未安装 / 控制器没有 `invoke`）。
    pub const NOT_SUPPORTED: &str = "NOT_SUPPORTED";
    /// **没有可执行动作的界面**（没有页面订阅事件流）：动作必须由 UI 里的插件执行。
    pub const UI_UNAVAILABLE: &str = "UI_UNAVAILABLE";

    /// **全部工具错误码**（给 `tools/list` 的 `outputSchema` 当 `enum`、给自检当清单用）。顺序 = 文档顺序；
    /// **新增码时必须同时加进来**（`oink-core/src/server/transport/mcp/tests/spec.rs` 校验工具 schema 的枚举来自本清单、清单无重复）。
    /// 只放**引用**不放字面量：错误码的字符串仍然只在本模块出现一次（闸门 `check-id-namespaces`）。
    pub const ALL: [&str; 18] = [
        LIMIT_EXCEEDED,
        NO_BOARD,
        BAD_ARGUMENTS,
        BAD_KIND,
        NOT_FOUND,
        NOT_A_TABLE,
        DB,
        IO,
        WRITE,
        DISABLED,
        RATE_LIMITED,
        PRECONDITION_FAILED,
        SEARCH_UNSUPPORTED,
        SEARCH_FAILED,
        ACTION_FAILED,
        ACTION_TIMEOUT,
        NOT_SUPPORTED,
        UI_UNAVAILABLE,
    ];
}

/// **`/ops` 端点层**的错误码（写核心自己的码在 `oink-core/src/server/canvas_adapter.rs` 的 `ApplyError::code()`）。
///
/// 与 [`share_error`] / [`tool_error`] 同理：这些串前端/模型会读到，**只能在这里写一次**。
pub mod ops_error {
    /// **同一个 `Idempotency-Key` 用在内容不同的请求上**：IETF 草案
    /// [draft-ietf-httpapi-idempotency-key-header](https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/)
    /// §2.2 要求 payload 不同就 MUST NOT 复用；我们**明确拒绝**（409、一个字节都不写），而不是静默回放上一次的响应。
    pub const IDEMPOTENCY_REUSED: &str = "IDEMPOTENCY_REUSED";
    /// 一次超过 100 条 op（`MAX_OPS`）。
    pub const TOO_MANY_OPS: &str = "TOO_MANY_OPS";
    /// 新建卡片撞已有 id。
    pub const CARD_EXISTS: &str = "CARD_EXISTS";
    /// 新建分组撞已有 id。
    pub const GROUP_EXISTS: &str = "GROUP_EXISTS";
}

/// **对话框失败的短码**（前端按它决定"要不要给设置页的链接"）。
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

/// **联系人批注**的错误码（`CONTACT_*`）：目标联系人不能接收新批注。
pub mod contact_error {
    /// 归档联系人不能接收新批注。
    pub const ARCHIVED: &str = "CONTACT_ARCHIVED";
    /// 只有 person 联系人能接收用户批注。
    pub const NOT_PERSON: &str = "CONTACT_NOT_PERSON";
}

/// **品牌图标库**的错误码（`BRAND_*`）。
pub mod brand_error {
    /// 图标库源不可用（tgz 缺失 / 损坏）。
    pub const SOURCE_UNAVAILABLE: &str = "BRAND_SOURCE_UNAVAILABLE";
}

/// **Discover** 的错误码（`DISCOVER_*`）。
pub mod discover_error {
    /// 内容源从未成功取过且本地无缓存。
    pub const NO_CACHE: &str = "DISCOVER_NO_CACHE";
}

/// **链接元数据抓取**的错误码。
pub mod link_error {
    /// 取不到标题 / 描述（B 站专用路径）。
    pub const NO_META: &str = "NO_META";
}
