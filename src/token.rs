//! 本地访问令牌的形状（`oinkd` 生成、`oinkd mcp` stdio 桥读取并校验）。
//!
//! `sk-` + 32 位十六进制 = 16 字节 CSPRNG；调用方先把文件内容 trim + 小写再判。

/// 令牌前缀。
pub const PREFIX: &str = "sk-";
/// 前缀后那段的字符数（十六进制 → 熵 = 位数 / 4）。
pub const BODY_LEN: usize = 32;

/// 只认一种形状：`sk-` + [`BODY_LEN`] 位十六进制（调用方已归一化成小写）。
pub fn is_wellformed(token: &str) -> bool {
    token
        .strip_prefix(PREFIX)
        .is_some_and(|body| body.len() == BODY_LEN && body.bytes().all(|b| b.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_the_pinned_shape() {
        assert!(is_wellformed("sk-0123456789abcdef0123456789abcdef"));
        assert!(!is_wellformed("sk-0123"));
        assert!(!is_wellformed("0123456789abcdef0123456789abcdef"));
        assert!(!is_wellformed("sk-0123456789abcdef0123456789abcdeg"));
    }
}
