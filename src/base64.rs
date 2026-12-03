//! base64 编解码的**唯一实现**（RFC 4648）。
//!
//! 只保留**标准**字母表 + `=` padding：`export` 的 `data:` URL（图片/字体内联）与 MCP 的
//! `Mcp-Name` / `Mcp-Param-*` 头（规范 `=?base64?…?=` sentinel）都是这一种。旧的
//! base64url 变体随 todo 卡退役（ADR-0008）一并删除。
//!
//! **纯模块**（不依赖 wasm / server feature）→ 两个 target 都编译，原生 target 有单测钉住
//! RFC 4648 已知向量（`cargo test --lib base64`）。

/// RFC 4648 标准字母表（`+` / `/`）。
const STANDARD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// 解码失败的两种原因（MCP 用英文错误文案）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// 出现了该字母表之外的字符
    BadChar(char),
    /// 尾部残余位不是补零（长度非法）
    BadLength,
}

/// 编码核心：按 `alphabet` 逐 3 字节取 4 个 6 位组；`padded` = 末尾是否补 `=`。
///
/// 已知向量见 `tests.rs`；无 padding 时尾部只输出**有效字符**（1 字节 → 2 字符，2 字节 → 3 字符）。
fn encode_with(alphabet: &[u8; 64], padded: bool, bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(alphabet[(n >> 18) as usize & 63] as char);
        out.push(alphabet[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(alphabet[(n >> 6) as usize & 63] as char);
        } else if padded {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(alphabet[n as usize & 63] as char);
        } else if padded {
            out.push('=');
        }
    }
    out
}

/// 解码核心：按 `alphabet` 逐字符取 6 位；**容忍 `=` padding 与换行/空白**
/// （有些客户端会折行或补齐，宽容比严格更有用；字符集之外的字符仍然报错）。
fn decode_with(alphabet: &[u8; 64], s: &str) -> Result<Vec<u8>, DecodeError> {
    let value = |c: u8| alphabet.iter().position(|&a| a == c).map(|i| i as u32);
    let mut out = Vec::with_capacity(s.len() / 4 * 3 + 3);
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    for c in s.bytes() {
        if c == b'=' || c == b'\n' || c == b'\r' || c == b' ' || c == b'\t' {
            continue;
        }
        let v = value(c).ok_or(DecodeError::BadChar(c as char))?;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    // 余下的 bits 必须是不足一字节的补零（否则说明长度非法）
    if bits >= 6 || acc != 0 {
        return Err(DecodeError::BadLength);
    }
    Ok(out)
}

/// 标准 base64 编码（RFC 4648 的标准字母表），**带 `=` padding**。
/// `export` 的 `data:` URL（图片/字体内联）用。
pub fn encode_standard_padded(bytes: &[u8]) -> String {
    encode_with(STANDARD, true, bytes)
}

/// 标准 base64 解码（带不带 `=` padding 都认）。
/// MCP 的 `Mcp-Name` / `Mcp-Param-*` 头收到的 `=?base64?…?=` sentinel 用。
pub fn decode_standard_padded(s: &str) -> Result<Vec<u8>, DecodeError> {
    decode_with(STANDARD, s)
}

#[cfg(test)]
mod tests;
