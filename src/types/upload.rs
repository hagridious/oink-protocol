//! 本地文件类型白名单与上传分类（唯一来源；`accept` 串由常量表派生）。

// 本地文件类型白名单只能有一份：sidebar 判定与 `<input accept>`、undo 粘贴判定、
// `oink-canvas/ui/src/cards/file.rs` 的「双击外部打开」、分享容器导入都从它派生。
// `src/types/tests.rs` 把 `accept` 串逐字节钉住：顺序与 `.avif` 的缺席都是行为的一部分。

/// Office / PDF → `file` 卡；顺序 = `accept` 串顺序，恰好是下面四个图标族群按顺序拼接。
pub const OFFICE_EXTS: [&str; 7] = ["doc", "docx", "xls", "xlsx", "ppt", "pptx", "pdf"];
/// `file` 卡图标族群（`oink-canvas/ui/src/cards/file.rs` 据此选图标）；四族之和 = [`OFFICE_EXTS`]。
pub const WORD_EXTS: [&str; 2] = ["doc", "docx"];
/// Excel 图标族群。
pub const EXCEL_EXTS: [&str; 2] = ["xls", "xlsx"];
/// PowerPoint 图标族群。
pub const PPT_EXTS: [&str; 2] = ["ppt", "pptx"];
/// PDF 图标族群。
pub const PDF_EXTS: [&str; 1] = ["pdf"];
/// Markdown → `note` 卡（服务端转 canonical `content`）。
pub const MARKDOWN_EXTS: [&str; 2] = ["md", "markdown"];

/// `.md` / `.txt` 文件导入的单文件上限（原始字节；不是 note 正文的全局上限）。
pub const NOTE_IMPORT_MAX_BYTES: usize = 512 * 1024;
/// 纯文本 → `note` 卡。
pub const TEXT_EXTS: [&str; 1] = ["txt"];
/// CSV → `table` 卡。
pub const CSV_EXTS: [&str; 1] = ["csv"];
/// CSV 导入上限；唯一来源是 [`NOTE_IMPORT_MAX_BYTES`]。
pub const TABLE_IMPORT_MAX_BYTES: usize = NOTE_IMPORT_MAX_BYTES;
/// 图片 → `image` 卡。刻意不含 `avif`：`accept` 串没有它，靠 `image/*` 的 mime 兜底收。
pub const IMAGE_EXTS: [&str; 7] = ["png", "jpg", "jpeg", "gif", "webp", "svg", "bmp"];
/// board 分享容器 `.oink`：Upload / 粘贴的导入预览入口，不建卡。
pub const SHARE_CONTAINER_EXT: &str = "oink";

/// 扩展名归一（去空白 + 小写）。
fn norm_ext(ext: &str) -> String {
    ext.trim().to_ascii_lowercase()
}

/// 是否 Office / PDF。
pub fn is_office_ext(ext: &str) -> bool {
    OFFICE_EXTS.contains(&norm_ext(ext).as_str())
}

pub fn is_word_ext(ext: &str) -> bool {
    WORD_EXTS.contains(&norm_ext(ext).as_str())
}

pub fn is_excel_ext(ext: &str) -> bool {
    EXCEL_EXTS.contains(&norm_ext(ext).as_str())
}

pub fn is_ppt_ext(ext: &str) -> bool {
    PPT_EXTS.contains(&norm_ext(ext).as_str())
}

pub fn is_pdf_ext(ext: &str) -> bool {
    PDF_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 Markdown（导入后落 note）。
pub fn is_markdown_ext(ext: &str) -> bool {
    MARKDOWN_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否纯文本；判定处须先排除 Markdown，见 [`upload_kind`]。
pub fn is_text_ext(ext: &str) -> bool {
    TEXT_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 CSV。
pub fn is_csv_ext(ext: &str) -> bool {
    CSV_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否图片；`image/*` 的 mime 兜底在 [`upload_kind`]。
pub fn is_image_ext(ext: &str) -> bool {
    IMAGE_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 board 分享容器 `.oink`。
pub fn is_share_container_ext(ext: &str) -> bool {
    norm_ext(ext) == SHARE_CONTAINER_EXT
}

/// 文件选择器的 `accept` 值：由上面几张表拼出。顺序固定 = Office → Markdown → 文本 → CSV → 图片 → `.oink`。
pub fn upload_accept_attr() -> String {
    let mut exts: Vec<&str> = Vec::new();
    exts.extend(OFFICE_EXTS);
    exts.extend(MARKDOWN_EXTS);
    exts.extend(TEXT_EXTS);
    exts.extend(CSV_EXTS);
    exts.extend(IMAGE_EXTS);
    exts.push(SHARE_CONTAINER_EXT);
    exts.iter().map(|e| format!(".{e}")).collect::<Vec<_>>().join(",")
}

/// 本地文件（侧栏 Upload / 系统粘贴）的分类结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadKind {
    /// `.oink` board 分享容器 → 导入预览（不建卡）。
    ShareContainer,
    /// → `note` 卡（Markdown 文本，标题取文件名）。
    Markdown,
    /// → `note` 卡。
    Text,
    /// → `table` 卡。
    Csv,
    /// → `image` 卡。
    Image,
    /// → `file` 卡。
    Office,
    /// 其余一律拒绝。
    Unsupported,
}

/// 按扩展名 + mime 分类（侧栏 Upload 与系统粘贴共用的唯一判定）。mime 只做兜底：图片 `image/*`、
/// 纯文本 `text/plain`、CSV `text/csv`。Markdown 必须先判：部分平台把 `.md` 的 mime 也报成 `text/plain`。
pub fn upload_kind(ext: &str, mime: &str) -> UploadKind {
    if is_share_container_ext(ext) {
        return UploadKind::ShareContainer;
    }
    if is_markdown_ext(ext) {
        return UploadKind::Markdown;
    }
    if is_text_ext(ext) || mime.starts_with("text/plain") {
        return UploadKind::Text;
    }
    if is_csv_ext(ext) || mime.starts_with("text/csv") || mime == "application/csv" {
        return UploadKind::Csv;
    }
    if is_office_ext(ext) {
        return UploadKind::Office;
    }
    if is_image_ext(ext) || mime.starts_with("image/") {
        return UploadKind::Image;
    }
    UploadKind::Unsupported
}
