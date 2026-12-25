//! Bilibili 视频 URL 的识别（`view=video`）：前端用它给 link 卡标 `view=video` 并拼官方播放器地址
//! （`oink-canvas/ui/src/cards/video.rs`）；服务端用它决定 `/api/fetch-meta` 是否走 B 站两步取标题
//! （`oink-core/src/server/capabilities/fetch_meta.rs`）。纯函数、零 IO，前后端共用唯一实现。

/// B 站域判定用的主机名片段。只做 `contains`，不做 URL 解析（查询串里出现也会过，靠 BV 形态校验兜底）。
pub const HOST: &str = "bilibili.com";

/// BV 号长度：`BV` 前缀 + 10 位 = **12 个字符**。
const BVID_LEN: usize = 12;

/// 从 URL 提取 BV 号（B 站域 + 形如 `BVxxxxxxxxxx` 的 12 位串；无则 `None`）。
/// 必须按字符取 12 个，不能按字节切：`&url[i..i + 12]` 在 BV 后跟多字节字符时会切在字符中间 panic，
/// 而域判定只看 `contains`，任意站点都能构造出这条输入。起点 `i` 是安全边界（前一个字节是 ASCII `B`）。
pub fn bvid_of(url: &str) -> Option<String> {
    if !url.to_lowercase().contains(HOST) {
        return None;
    }
    let bytes = url.as_bytes();
    let mut i = 0;
    // 先按字节粗筛：剩余不足 12 字节时不可能凑够 12 个字符。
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
    //! `bilibili::bvid_of` 的单测：域/形态判定 + 字符安全。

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

    /// BV 后面跟多字节字符时不能 panic（按字节切会切在 UTF-8 字符中间）；这里按 `char` 取 12 个。
    #[test]
    fn is_char_safe() {
        assert_eq!(bvid_of("https://evil.com/?q=bilibili.com&BV啊啊啊啊啊啊"), None);
        assert_eq!(bvid_of("https://bilibili.com/BV啊"), None);
        // 长度够 12 个字符、但第 3 个不是 ASCII 字母数字 → 不认。
        assert_eq!(bvid_of("https://bilibili.com/BV中中中中中中中"), None);
        // 正例：BV 后跟多字节字符，但 BV 号本身合法。
        assert_eq!(
            bvid_of("https://bilibili.com/video/BV1xx411c7mD?t=中").as_deref(),
            Some("BV1xx411c7mD")
        );
    }
}
