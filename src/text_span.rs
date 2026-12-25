//! 大小写不敏感地在文本里定位关键词（`oink-umbrella/docs/features/24-search.md`）：服务端算命中位置、
//! 前端包 `<mark>`，共用这一份实现。下标按字节给，但两端一定落在字符边界上，可直接切片。
//! [`fingerprint`] 给一段文字算短指纹，前端判断高亮留下的半段是否还是原来那段
//! （`oink-canvas/ui/src/text_highlight.rs`）。

/// 大小写不敏感地在 `s` 里找 `needle`（调用方先把关键词小写），返回 `(字节起点, 命中的字节长度)`，
/// 两端一定落在 `s` 的字符边界上（可直接切片 / 建 `Range`）。
/// 快路：整体小写一次再 `find`，O(n)；逐字符把剩余文本重新小写是 O(n²)（6KB 正文 ≈ 18MB 临时串，
/// 没命中的查询要扫到底，3000 张卡的库上约 1.5 秒）。
/// 慢路：小写改变了字符字节长度（如 `İ` U+0130 → `i` + 组合点）时逐字符比较，两端仍按整字符算
/// （`Range` 建在非边界上会 panic）。
pub fn find_lower_span(s: &str, needle: &str) -> Option<(usize, usize)> {
    if needle.is_empty() {
        return Some((0, 0));
    }
    if lowercase_aligned(s) {
        // 小写后字节长度不变 → 两串字节下标一一对应，`find` 的下标就是原串边界。
        let byte = s.to_lowercase().find(needle)?;
        return Some((byte, needle.len()));
    }
    s.char_indices()
        .find_map(|(byte, _)| match_len_lower(&s[byte..], needle).map(|len| (byte, len)))
}

/// 一段文字的指纹（FNV-1a 64 位，十六进制）：只回答「这段还是不是原来那段」。非加密、不抗碰撞，
/// 用来替代「把用户正文抄一份挂在属性里」，所以同串同值、异串异值。
pub fn fingerprint(s: &str) -> String {
    format!("{:016x}", crate::ops::fnv1a64(s.as_bytes()))
}

/// 小写是否逐字符保持字节长度（`İ` / `ẞ` 之类会变长，走慢路）。
pub fn lowercase_aligned(s: &str) -> bool {
    let low = s.to_lowercase();
    s.chars().count() == low.chars().count() && s.chars().zip(low.chars()).all(|(a, b)| a.len_utf8() == b.len_utf8())
}

/// `hay` 的小写是否以 `needle`（已小写）开头；是 → 返回 `hay` 里被这次匹配整字符用掉的字节数。
/// 慢路专用，见 [`find_lower_span`]。
fn match_len_lower(hay: &str, needle: &str) -> Option<usize> {
    let mut want = needle.chars();
    let mut w = want.next()?;
    let mut used = 0usize;
    for c in hay.chars() {
        used += c.len_utf8();
        for lc in c.to_lowercase() {
            if lc != w {
                return None;
            }
            match want.next() {
                Some(next) => w = next,
                None => return Some(used), // 关键词用完（可能停在一个字符的小写展开中间）
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    //! `text_span` 的单测（外置到 `foo/tests.rs`）。

    use super::*;

    /// 大小写不敏感地找，且两端都落在字符边界上；快路是整体小写后直接换算字节下标。
    #[test]
    fn find_lower_span_is_linear_on_the_fast_path_and_reports_char_boundaries() {
        // 快路：小写不改变字符的字节长度
        let s = "我是一段中文ABC文字";
        assert_eq!(
            find_lower_span(s, "abc"),
            Some((18, 3)),
            "多字节前缀后：字节起点 + 命中长度"
        );
        assert_eq!(&s[18..21], "ABC", "两端都是字符边界，切片安全");
        // 长文本靠后的命中。
        let long = "填充内容。".repeat(400) + "muskmelon";
        let (byte, len) = find_lower_span(&long, "muskmelon").expect("长正文里也要命中");
        assert_eq!(
            (byte, len),
            (6000, 9),
            "400 × 「填充内容。」= 6000 字节（返回的是**字节**下标）"
        );
        assert_eq!(&long[byte..byte + len], "muskmelon");
        assert_eq!(find_lower_span("abc", ""), Some((0, 0)), "空关键词 = 开头");
        assert_eq!(find_lower_span(s, "没有这个词"), None);
        assert!(lowercase_aligned(s), "中日韩 + ASCII 走快路");
    }

    /// 小写改变了字符字节长度（`İ` U+0130 → `i` + 组合点）：走慢路，但下标仍必须是原串的字符边界，
    /// 否则会切在字符中间直接 panic。
    #[test]
    fn find_lower_span_keeps_boundaries_when_lowercase_changes_length() {
        assert!(!lowercase_aligned("İ"), "`İ` 小写后变长 → 慢路");
        // `İ中` 的小写是 `i̇中`，字节 3 在原串里是「中」的中间。
        let s = "İ中";
        let (byte, len) = find_lower_span(s, "中").expect("必须命中「中」");
        assert_eq!((byte, len), (2, 3), "命中「中」：原串字节 2..5");
        assert_eq!(&s[byte..byte + len], "中", "切出来正好是关键词");
        // 命中小写展开出来的 ASCII 字母：至少不 panic、且落在整字符上。
        let (byte, len) = find_lower_span("İSTANBUL", &"İSTANBUL".to_lowercase()).expect("大小写不敏感");
        assert_eq!((byte, len), (0, 9), "整段命中：`İ` 算一个整字符（2 字节）");
        assert!("İSTANBUL".is_char_boundary(byte + len));
    }

    /// 指纹只回答「还是不是原来那段」：同串同值、异串异值、空串也有确定值、定长十六进制。
    #[test]
    fn fingerprint_tells_whether_the_text_is_unchanged() {
        assert_eq!(fingerprint("我是一段中文"), fingerprint("我是一段中文"));
        assert_ne!(fingerprint("我是一段中文"), fingerprint("我是一段中"));
        assert_ne!(fingerprint(""), fingerprint("a"));
        assert_eq!(fingerprint("").len(), 16, "定长十六进制");
        assert_eq!(fingerprint("a"), fingerprint("a"), "确定性（不掺随机/时间）");
    }
}
