//! 本地文件类型白名单与上传分类（唯一来源；`accept` 串由常量表派生）。

// ───────────── 本地文件类型白名单与判定（唯一来源） ─────────────
//
// 这张白名单只能有一份：sidebar 的处理器判定与 `<input accept>` 串、undo 的粘贴判定、`oink-canvas/ui/src/cards/file.rs` 的
// 「双击外部打开」、分享容器导入都从它派生（抄多份的代价是真的：`.bmp`/`.avif` 只在一边认得，见 `src/mime.rs` 的模块注释）。
// `src/types/tests.rs` 把 `accept` 串**逐字节**钉住：顺序与 `.avif` 的缺席都是行为的一部分。

/// Office / PDF → `file` 卡（`docs/features/09-card-file.md`）。顺序 = `accept` 串顺序，
/// 且**恰好**是下面四个图标族群按顺序拼接（`src/types/tests.rs` 有断言钉住）。
pub const OFFICE_EXTS: [&str; 7] = ["doc", "docx", "xls", "xlsx", "ppt", "pptx", "pdf"];
/// `file` 卡的图标族群（`oink-canvas/ui/src/cards/file.rs` 据此选 Word 图标）。四族之和 = [`OFFICE_EXTS`]。
pub const WORD_EXTS: [&str; 2] = ["doc", "docx"];
/// 见 [`WORD_EXTS`]（Excel 图标）。
pub const EXCEL_EXTS: [&str; 2] = ["xls", "xlsx"];
/// 见 [`WORD_EXTS`]（PowerPoint 图标）。
pub const PPT_EXTS: [&str; 2] = ["ppt", "pptx"];
/// 见 [`WORD_EXTS`]（PDF 图标）。
pub const PDF_EXTS: [&str; 1] = ["pdf"];
/// Markdown → `note` 卡（服务端转 canonical `content`）。
pub const MARKDOWN_EXTS: [&str; 2] = ["md", "markdown"];

/// `.md` / `.txt` **文件导入**的单文件上限（按原始字节；不是 note 正文的全局上限）。
pub const NOTE_IMPORT_MAX_BYTES: usize = 512 * 1024;
/// 纯文本 → `note` 卡（`docs/features/04-card-note.md`）。
pub const TEXT_EXTS: [&str; 1] = ["txt"];
/// CSV → `table` 卡（`docs/features/30-card-table.md`）。
pub const CSV_EXTS: [&str; 1] = ["csv"];
/// CSV 导入上限；与 md/txt 同为 512KB（同一个值的唯一来源仍是 [`NOTE_IMPORT_MAX_BYTES`]）。
pub const TABLE_IMPORT_MAX_BYTES: usize = NOTE_IMPORT_MAX_BYTES;
/// 图片 → `image` 卡。**刻意不含 `avif`**：`accept` 串今天没有它，而 `image/*` 的
/// mime 兜底仍能收（`avif` 是「只走 mime」的类型），加进表里会改变 `accept` 字节。
pub const IMAGE_EXTS: [&str; 7] = ["png", "jpg", "jpeg", "gif", "webp", "svg", "bmp"];
/// board 分享容器 `.oink`：Upload / 粘贴的**导入预览**入口，不建卡（`features/21`）。
pub const SHARE_CONTAINER_EXT: &str = "oink";

/// 扩展名归一（去空白 + 小写）；判定统一走它，免得大小写/空白在各调用点各写一遍。
fn norm_ext(ext: &str) -> String {
    ext.trim().to_ascii_lowercase()
}

/// 是否 Office / PDF（`file` 卡类型）。
pub fn is_office_ext(ext: &str) -> bool {
    OFFICE_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 Word 族群（`file` 卡的 Word 图标）。
pub fn is_word_ext(ext: &str) -> bool {
    WORD_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 Excel 族群（`file` 卡的 Excel 图标）。
pub fn is_excel_ext(ext: &str) -> bool {
    EXCEL_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 PowerPoint 族群（`file` 卡的 PPT 图标）。
pub fn is_ppt_ext(ext: &str) -> bool {
    PPT_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 PDF（`file` 卡的 PDF 图标）。
pub fn is_pdf_ext(ext: &str) -> bool {
    PDF_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 Markdown（`.md` / `.markdown` 文件；导入后落 note）。
pub fn is_markdown_ext(ext: &str) -> bool {
    MARKDOWN_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否纯文本（`note` 卡类型；判定处仍须先排除 Markdown，见 [`upload_kind`]）。
pub fn is_text_ext(ext: &str) -> bool {
    TEXT_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 CSV（`table` 卡类型）。
pub fn is_csv_ext(ext: &str) -> bool {
    CSV_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否图片（`image` 卡类型；`image/*` 的 mime 兜底在 [`upload_kind`] 里）。
pub fn is_image_ext(ext: &str) -> bool {
    IMAGE_EXTS.contains(&norm_ext(ext).as_str())
}

/// 是否 board 分享容器 `.oink`（导入预览，不建卡）。
pub fn is_share_container_ext(ext: &str) -> bool {
    norm_ext(ext) == SHARE_CONTAINER_EXT
}

/// 文件选择器的 `accept` 值：**由上面几张表拼出**（不手抄第二份字面量）。
///
/// 顺序固定 = Office → Markdown → 文本 → CSV → 图片 → `.oink`，**逐字节**就是浏览器的 `accept`
/// （`src/types/tests.rs` 的断言钉住）。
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

/// 本地文件（侧栏 Upload / 系统粘贴）的**分类结果**。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadKind {
    /// `.oink` board 分享容器 → 导入预览（不建卡）
    ShareContainer,
    /// → `note` 卡（Markdown 文本，标题取文件名）
    Markdown,
    /// → `note` 卡
    Text,
    /// → `table` 卡
    Csv,
    /// → `image` 卡
    Image,
    /// → `file` 卡
    Office,
    /// 其余一律拒绝
    Unsupported,
}

/// 按扩展名 + mime 分类（侧栏 Upload 与系统粘贴共用的**唯一判定**）。
///
/// mime 只做兜底（与 `accept` 串同口径）：图片 `image/*`、纯文本 `text/plain`、CSV `text/csv`。**Markdown 必须先判**：部分平台（如 Windows 注册表）把 `.md` 的 mime 也报成 `text/plain`，先判 txt 会丢掉 Markdown 的扩展名信息（标题/导入口径仍需要它）。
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
