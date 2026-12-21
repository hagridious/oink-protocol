//! 跨端 HTTP 头名（`oinkd`、canvas UI/host、内置 agent 共用）。
//!
//! HTTP 头名大小写不敏感；常量用 `HeaderName` 的规范小写，`reqwest` 与 `HeaderMap` 都接受。

/// MCP 协议版本（modern 每个 POST 必带；legacy 握手后也带）。
pub const MCP_PROTOCOL_VERSION: &str = "mcp-protocol-version";
/// MCP 方法名（所有请求必带）。
pub const MCP_METHOD: &str = "mcp-method";
/// MCP 名称源字段（`tools/call` / `resources/read` 必带）。
pub const MCP_NAME: &str = "mcp-name";
/// 条件写幂等键（`POST /api/collections/{id}/ops`、`POST /api/cards/{id}/actions/{action_id}`）。
pub const IDEMPOTENCY_KEY: &str = "idempotency-key";
/// 前端页面会话标识（事件回带；页面忽略自己的回声）。
pub const OINK_CLIENT: &str = "x-oink-client";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_lowercase_header_names() {
        for name in [MCP_PROTOCOL_VERSION, MCP_METHOD, MCP_NAME, IDEMPOTENCY_KEY, OINK_CLIENT] {
            assert!(name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'));
        }
    }
}
