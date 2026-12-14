//! Bilibili 视频 URL 的识别（`docs/features/05-card-link.md` 的 `view=video`）。
//!
//! **前后端共用的唯一实现**：前端用它把 Bilibili URL 的 link 卡标成 `view=video`
//! 并拼出官方播放器地址（`oink-canvas/ui/src/cards/video.rs`）；服务端用它决定 `/api/fetch-meta` 是否走
//! 「B 站两步取标题」的特判路径（`oink-core/src/server/capabilities/fetch_meta.rs`）。
//!
//! **为什么单独成模块**：这段判定只在这里实现一次，前后端共用同一份。
//! 两份实现并存时，「按字节切 `&url[i..i + 12]`、BV 后面跟多字节字符时 panic」这类缺陷
//! 只会有一份被改到，另一份照旧；收在一处之后，缺陷不可能只修一半。
//!
//! 本模块是**纯函数、零 IO**：不依赖 wasm 也不依赖 `server` feature，两个 target 都编译
//! （原生 target 因此能直接跑单测）。

/// B 站**域判定**用的主机名片段。
///
/// 刻意只做 `contains`，不做 URL 解析（含其宽松之处：查询串里出现
/// `bilibili.com` 也会过这一关，后面还有 BV 形态校验兜底）。
pub const HOST: &str = "bilibili.com";

/// BV 号长度：`BV` 前缀 + 10 位 = **12 个字符**。
const BVID_LEN: usize = 12;

/// 从 URL 提取 BV 号（B 站域 + 形如 `BVxxxxxxxxxx` 的 12 位串；无则 `None`）。
///
/// **按字符取，不按字节切**：`&url[i..i + 12]` 在 BV 后面跟着多字节字符时会切在字符中间
/// → panic，而域判定只看 `contains`，所以任意站点都能构造出这条用户可控的输入
/// （例如 `https://evil.com/?q=bilibili.com&BV啊啊啊啊`）。起点 `i` 本身是安全的字符边界
///前面刚比过 `bytes[i] == b'B'`，而 UTF-8 的续接字节恒 ≥ `0x80`，不可能是 ASCII 的
/// `B`/`V`，因此「往后 12 个」按字符数取，不按字节数。
pub fn bvid_of(url: &str) -> Option<String> {
    if !url.to_lowercase().contains(HOST) {
        return None;
    }
    let bytes = url.as_bytes();
    let mut i = 0;
    // 先按**字节**粗筛：剩余不足 12 字节时不可能凑够 12 个字符。
    while i + BVID_LEN <= bytes.len() {
        if &bytes[i..i + 2] == b"BV" {
            let cand: String = url[i..].chars().take(BVID_LEN).collect();
            // 长度必须正好 12 个字符，且后 10 位全是 ASCII 字母数字。
            if cand.chars().count() == BVID_LEN && cand[2..].chars().all(|c| c.is_ascii_alphanumeric()) {
                return Some(cand);
            }
        }
        i += 1;
    }
    None
}

/// 分 P 参数 `?p=N`（缺省 1）。
pub fn page_of(url: &str) -> i64 {
    for m in url.split('?').nth(1).into_iter().flat_map(|q| q.split('&')) {
        let kv: Vec<&str> = m.splitn(2, '=').collect();
        if kv.len() == 2
            && kv[0] == "p"
            && let Ok(p) = kv[1].parse::<i64>()
            && p >= 1
        {
            return p;
        }
    }
    1
}

/// 可嵌入播放的官方 embed URL；无 BV 号返回 `None`。
pub fn embed_url(url: &str) -> Option<String> {
    let bvid = bvid_of(url)?;
    let page = page_of(url);
    Some(format!(
        "https://player.bilibili.com/player.html?bvid={bvid}&page={page}&high_quality=1&danmaku=0&autoplay=0"
    ))
}

#[cfg(test)]
mod tests {
    //! `bilibili::bvid_of` 的单元测试：域/形态判定 + **字符安全**（原生 target 跑）。

    use super::*;

    #[test]
    fn extracts_ascii_bv() {
        assert_eq!(
            bvid_of("https://www.bilibili.com/video/BV1xx411c7mD").as_deref(),
            Some("BV1xx411c7mD")
        );
        assert_eq!(bvid_of("https://example.com/BV1xx411c7mD"), None); // 非 B 站域 → 不认
        assert_eq!(bvid_of("https://www.bilibili.com/video/av12345"), None);
    }

    /// **BV 后面跟多字节字符时不能 panic**：按**字节**切 `&url[i..i + 12]`，切在 UTF-8
    /// 字符中间就 panic；而域判定只看 `to_lowercase().contains("bilibili.com")`，所以任意站点
    /// （`https://evil.com/?q=bilibili.com&BV中中中`）都能构造出这条用户可控的 panic。
    /// 这里按 `char` 取 12 个。
    #[test]
    fn is_char_safe() {
        assert_eq!(bvid_of("https://evil.com/?q=bilibili.com&BV啊啊啊啊啊啊"), None);
        assert_eq!(bvid_of("https://bilibili.com/BV啊"), None);
        // 长度够 12 个字符、但第 3 个字符不是 ASCII 字母数字 → 也不认
        assert_eq!(bvid_of("https://bilibili.com/BV中中中中中中中"), None);
        // 正例仍在：BV 后面跟着多字节字符，但 BV 号本身是合法 ASCII
        assert_eq!(
            bvid_of("https://bilibili.com/video/BV1xx411c7mD?t=中").as_deref(),
            Some("BV1xx411c7mD")
        );
    }
}
