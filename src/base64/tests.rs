//! `src/base64.rs` 的单元测试：RFC 4648 已知向量 + padding 宽容。

use super::*;

/// RFC 4648 的标准已知向量（标准字母表 + `=` padding）。
#[test]
fn standard_padded_rfc4648_vectors() {
    assert_eq!(encode_standard_padded(b""), "");
    assert_eq!(encode_standard_padded(b"f"), "Zg==");
    assert_eq!(encode_standard_padded(b"fo"), "Zm8=");
    assert_eq!(encode_standard_padded(b"foo"), "Zm9v");
    assert_eq!(encode_standard_padded(b"foob"), "Zm9vYg==");
    assert_eq!(encode_standard_padded(b"fooba"), "Zm9vYmE=");
    assert_eq!(encode_standard_padded(b"foobar"), "Zm9vYmFy");
}

/// 全 256 字节值都不 panic，且标准输出长度恒为 `4 * ceil(n/3)`。
#[test]
fn roundtrip_lengths_across_all_bytes() {
    let all: Vec<u8> = (0u16..=255).map(|b| b as u8).collect();
    for n in 0..=all.len() {
        let s = encode_standard_padded(&all[..n]);
        assert_eq!(s.len(), n.div_ceil(3) * 4, "n={n}");
    }
}

/// 解码：**带不带 padding 都认**（MCP 的 sentinel 与折行客户端各自宽容）。
#[test]
fn decode_round_trips_standard() {
    let all: Vec<u8> = (0u16..=255).map(|b| b as u8).collect();
    for n in 0..=all.len() {
        let bytes = &all[..n];
        assert_eq!(
            decode_standard_padded(&encode_standard_padded(bytes)),
            Ok(bytes.to_vec()),
            "n={n}"
        );
    }
    // RFC 4648 已知向量（含 padding 的与去掉 padding 的都要能解）
    assert_eq!(decode_standard_padded("Zm9vYmFy"), Ok(b"foobar".to_vec()));
    assert_eq!(decode_standard_padded("Zm9vYg=="), Ok(b"foob".to_vec()));
    assert_eq!(decode_standard_padded("Zm9vYg"), Ok(b"foob".to_vec()));
    // 折行/空白宽容（有些 HTTP 客户端会折行）
    assert_eq!(decode_standard_padded("Zm9v\r\n YmFy"), Ok(b"foobar".to_vec()));
    // 空串 = 空字节（是否允许由调用方判）
    assert_eq!(decode_standard_padded(""), Ok(Vec::new()));
}

/// 解码的两种失败：字母表之外的字符、尾部残余位不是补零。
#[test]
fn decode_rejects_bad_characters_and_bad_length() {
    assert_eq!(decode_standard_padded("!!!!"), Err(DecodeError::BadChar('!')));
    assert_eq!(decode_standard_padded("Z"), Err(DecodeError::BadLength));
    assert_eq!(decode_standard_padded("Zm9vY"), Err(DecodeError::BadLength));
    assert_eq!(decode_standard_padded("-_"), Err(DecodeError::BadChar('-')));
}
