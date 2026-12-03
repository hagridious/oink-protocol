//! `mime` 表的**漂移闸门**（原生 target 跑）：两个方向互逆、并集完整、兜底明确。

use super::*;

/// 两个方向必须**互逆**：`ext_for(None, t.mime)` 必须回到该 mime 的首选扩展名，
/// `mime_of_ext(首选扩展名)` 必须回到该 mime。
///
/// 收口前的漂移正是这条不成立：`.bmp`/`.avif` 在扩展名方向认得、在 mime 方向不认识。
#[test]
fn both_directions_are_inverse() {
    for t in TABLE {
        let primary = t.extensions[0];
        assert_eq!(ext_for(None, t.mime), primary, "mime→ext 不是首选扩展名：{}", t.mime);
        assert_eq!(mime_of_ext(primary), t.mime, "ext→mime 丢了：{primary}");
        // 别名（jpg/jpeg、md/markdown）也必须认得，且回到同一个 mime
        for alias in t.extensions {
            assert_eq!(mime_of_ext(alias), t.mime, "别名没认：{alias}");
        }
    }
}

/// 前端上传白名单里出现过的图片类型，**mime 方向也必须认得**（两处各写一遍就会漂移）。
#[test]
fn upload_image_types_are_known_in_both_directions() {
    // 每对 = (首选扩展名, mime)；别名（jpeg）由 `both_directions_are_inverse` 覆盖。
    for (ext, mime) in [
        ("png", "image/png"),
        ("jpg", "image/jpeg"),
        ("gif", "image/gif"),
        ("webp", "image/webp"),
        ("svg", "image/svg+xml"),
        ("bmp", "image/bmp"),
        ("avif", "image/avif"),
    ] {
        assert_eq!(mime_of_ext(ext), mime);
        assert_eq!(ext_for(None, mime), ext);
    }
    // Office/PDF/文本 一组同样双向
    for (ext, mime) in [
        ("pdf", "application/pdf"),
        ("doc", "application/msword"),
        (
            "docx",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        ),
        ("xls", "application/vnd.ms-excel"),
        (
            "xlsx",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        ("ppt", "application/vnd.ms-powerpoint"),
        (
            "pptx",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        ),
        ("md", "text/markdown"),
        ("txt", "text/plain"),
    ] {
        assert_eq!(mime_of_ext(ext), mime);
        assert_eq!(ext_for(None, mime), ext);
    }
}

/// 兜底与容错：未知值、大小写、前导点、mime 参数、以及"文件名优先但不信不可信后缀"。
#[test]
fn fallbacks_and_tolerance() {
    assert_eq!(mime_of_ext("weird"), FALLBACK_MIME);
    assert_eq!(mime_of_ext(""), FALLBACK_MIME);
    assert_eq!(ext_for_mime("application/unknown"), FALLBACK_EXT);
    // 大小写 / 前导点 / 空白都容错
    assert_eq!(mime_of_ext("SVG"), "image/svg+xml");
    assert_eq!(mime_of_ext(".PNG"), "image/png");
    assert_eq!(mime_of_ext("  md  "), "text/markdown");
    // mime 带参数（请求头原值）也能认
    assert_eq!(ext_for_mime("image/png; charset=utf-8"), "png");
    assert_eq!(ext_for(Some("a.png"), "image/png; charset=utf-8"), "png");
    // 文件名优先于 mime；不可信后缀（超长 / 非字母数字）一律回落到 mime
    assert_eq!(ext_for(Some("photo.WEBP"), "image/png"), "webp");
    assert_eq!(ext_for(Some("x.verylongext"), "image/png"), "png");
    assert_eq!(ext_for(Some("noext"), "image/png"), "png");
    assert_eq!(ext_for(Some(".hidden"), "image/png"), "png");
    assert_eq!(ext_for(None, "application/unknown"), FALLBACK_EXT);
}

/// `.md` 建议名：空名兜底、缺后缀补齐、已有 `.md` 不重复补（大小写不敏感）。
#[test]
fn md_file_name_normalizes() {
    assert_eq!(md_file_name("报告"), "报告.md");
    assert_eq!(md_file_name("报告.md"), "报告.md");
    assert_eq!(md_file_name("README.MD"), "README.MD");
    assert_eq!(md_file_name("  笔记  "), "笔记.md");
    assert_eq!(md_file_name("a/b:c*"), "a-b-c-.md");
    assert_eq!(md_file_name(""), "note.md");
    assert_eq!(md_file_name("   "), "note.md");
}

#[test]
fn note_md_file_name_prefers_title_then_first_line() {
    assert_eq!(note_md_file_name("报告", "# 正文"), "报告.md");
    assert_eq!(note_md_file_name("", "# 项目计划\n正文"), "项目计划.md");
    assert_eq!(note_md_file_name("", ""), "note.md");
    assert_eq!(note_md_file_name("CON", ""), "_CON.md");
    assert_eq!(note_md_file_name("", &"x".repeat(80)), format!("{}.md", "x".repeat(60)));
}
