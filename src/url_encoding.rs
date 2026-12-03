//! RFC 3986 的百分号编码（percent-encoding）**唯一实现**。
//!
//! unreserved = `ALPHA / DIGIT / "-" / "." / "_" / "~"`，其余字节编码成**大写**十六进制的 `%XX`
//! （RFC 3986 §2.1）；UTF-8 先按字节展开，所以多字节字符是逐字节编码。
//! 所有 URL 拼接与查询串都必须走这里，不要手写 `encodeURIComponent` 的等价物。

/// RFC 3986 percent-encode：只放行 unreserved 字符集，其余字节编码成大写 `%XX`。
pub fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(*b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::percent_encode;

    /// RFC 3986 的 2.3 节 unreserved 集合逐字放行（这是"哪些不编码"的权威口径）。
    #[test]
    fn unreserved_passes_through() {
        let unreserved = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
        assert_eq!(percent_encode(unreserved), unreserved);
    }

    /// RFC 3986 的 2.2 节 reserved（gen-delims + sub-delims）全部要编码，尤其 `!'()*` 这几个
    /// `encodeURIComponent` 会放行的字符，本函数必须编码（这正是两份不能互相替代的原因）。
    #[test]
    fn reserved_chars_are_encoded() {
        assert_eq!(percent_encode(":/?#[]@"), "%3A%2F%3F%23%5B%5D%40");
        assert_eq!(percent_encode("!$&'()*+,;="), "%21%24%26%27%28%29%2A%2B%2C%3B%3D");
    }

    /// 空格、`%` 与 UTF-8 多字节字符：`%` 一律 `%25`（不会把已编码串再放行），多字节逐字节大写十六进制。
    #[test]
    fn space_percent_and_multibyte() {
        assert_eq!(percent_encode(" "), "%20");
        assert_eq!(percent_encode("%"), "%25");
        // "中" = E4 B8 AD；"é" = C3 A9（断言十六进制是**大写**）
        assert_eq!(percent_encode("中"), "%E4%B8%AD");
        assert_eq!(percent_encode("é"), "%C3%A9");
    }

    /// 真实调用形态：板名 / 容器文件名（含空格、`#`、中文）。
    #[test]
    fn realistic_names() {
        assert_eq!(percent_encode("board.oink"), "board.oink");
        assert_eq!(percent_encode("My Board #2.oink"), "My%20Board%20%232.oink");
        assert_eq!(percent_encode("画板 1.oink"), "%E7%94%BB%E6%9D%BF%201.oink");
    }

    /// 输出**只含** unreserved 与 `%`（`%` 后面必跟两位大写十六进制），任何放行的字节都逃不出这个字母表。
    #[test]
    fn output_alphabet_is_ascii_safe() {
        let encoded = percent_encode("你好 world/100%!?");
        assert!(encoded.is_ascii());
        assert_eq!(encoded, "%E4%BD%A0%E5%A5%BD%20world%2F100%25%21%3F");
    }
}
