//! MCP 的 wire 常量与头值编解码（`oinkd` / 内置 agent / 外部 MCP 客户端必须逐字一致）。
//!
//! 规范原文见 `docs/notes/mcp.md` 与 MCP `2026-07-28` 的 Standard Request Headers / Value Encoding；
//! 这里只放两侧共用的纯逻辑，不做传输与 I/O。

/// modern 协议版本（`MCP-Protocol-Version` / `_meta` 里的版本值）。
pub const MODERN_VERSION: &str = "2026-07-28";
/// legacy 协议版本（仅 `initialize` 握手回应与旧客户端兼容）。
pub const LEGACY_VERSION: &str = "2025-11-25";

/// `_meta` 里的协议版本键（规范保留键）。
pub const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
/// `_meta` 里的客户端能力键。
pub const META_CLIENT_CAPS: &str = "io.modelcontextprotocol/clientCapabilities";
/// `_meta` 里的服务端信息键。
pub const META_SERVER_INFO: &str = "io.modelcontextprotocol/serverInfo";
/// `_meta` 里的客户端信息键。
pub const META_CLIENT_INFO: &str = "io.modelcontextprotocol/clientInfo";

/// base64 sentinel 的前后缀（规范 `2026-07-28`「Value Encoding」：大小写敏感、必须恰好这样写）。
pub const B64_SENTINEL_PREFIX: &str = "=?base64?";
/// 见 [`B64_SENTINEL_PREFIX`]。
pub const B64_SENTINEL_SUFFIX: &str = "?=";

/// `Mcp-Name` 的源字段：`tools/call` → `params.name`，`resources/read` → `params.uri`；
/// 其余方法不要求、也不校验（服务端与 stdio 桥共用这一份）。
pub fn name_source(params: &serde_json::Value, method: &str) -> Option<String> {
    let key = match method {
        "tools/call" => "name",
        "resources/read" => "uri",
        _ => return None,
    };
    Some(params.get(key).and_then(|v| v.as_str()).unwrap_or_default().to_string())
}

/// 头值编码：可打印 ASCII 且不撞哨兵 → 原样；否则 `=?base64?…?=`。
pub fn encode_header_value(value: &str) -> String {
    let plain_safe = !value.is_empty()
        && value.bytes().all(|b| (0x21..=0x7e).contains(&b))
        && !value.starts_with(B64_SENTINEL_PREFIX)
        && !value.ends_with(B64_SENTINEL_SUFFIX);
    if plain_safe {
        value.to_string()
    } else {
        format!(
            "{B64_SENTINEL_PREFIX}{}{B64_SENTINEL_SUFFIX}",
            crate::base64::encode_standard_padded(value.as_bytes())
        )
    }
}

/// 头值解码失败（base64 坏了 / 不是合法 UTF-8）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderDecodeError;

/// 头值 → 明文：`=?base64?…?=` 先按标准 base64 解码（服务端 **MUST** 在比对前解码），
/// 其余原样；解码失败 / 不是合法 UTF-8 → `Err(HeaderDecodeError)`。
pub fn decode_header_value(raw: &str) -> Result<String, HeaderDecodeError> {
    let Some(inner) = raw
        .strip_prefix(B64_SENTINEL_PREFIX)
        .and_then(|s| s.strip_suffix(B64_SENTINEL_SUFFIX))
    else {
        return Ok(raw.to_string());
    };
    let bytes = crate::base64::decode_standard_padded(inner).map_err(|_| HeaderDecodeError)?;
    String::from_utf8(bytes).map_err(|_| HeaderDecodeError)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_values_round_trip_and_plain_values_stay_plain() {
        assert_eq!(encode_header_value("tools/call"), "tools/call");
        let encoded = encode_header_value("名前 with space");
        assert!(encoded.starts_with(B64_SENTINEL_PREFIX), "{encoded}");
        assert_eq!(decode_header_value(&encoded), Ok("名前 with space".to_string()));
        assert_eq!(decode_header_value("plain"), Ok("plain".to_string()));
        assert!(decode_header_value("=?base64?%%%?=").is_err());
    }

    #[test]
    fn values_that_look_like_sentinels_are_encoded() {
        let raw = format!("{B64_SENTINEL_PREFIX}x{B64_SENTINEL_SUFFIX}");
        let encoded = encode_header_value(&raw);
        assert_ne!(encoded, raw);
        assert_eq!(decode_header_value(&encoded), Ok(raw));
    }
}
