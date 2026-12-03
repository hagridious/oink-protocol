//! media type（mime <-> 扩展名）的**唯一表**，前后端、上传/下载/导入/导出共用。
//!
//! **为什么单独成模块**：表只此一份；散成多份会漂移：例如上传白名单放行 `.bmp`/`.avif`，而
//! `mime_of_ext("bmp")` 回 `application/octet-stream`，板封面落库的 mime 与导入预览就对不上。
//! 双向都从 [`TABLE`] 派生，加一条只改一处。
//!
//! 本模块是**纯数据 + 纯函数**：不依赖 wasm，也不依赖 `server` feature，两个 target 都编译
//! （因此原生 target 能直接跑单测，漂移正是靠这些单测挡住的）。

pub struct MediaType {
    pub mime: &'static str,
    /// 该 mime 认的扩展名（不含点）；**第一个 = 首选**，落盘与"保存建议名"都用它。
    pub extensions: &'static [&'static str],
}

/// 全部映射。加一个类型 = 加一行（两个方向自动都认得）。
pub const TABLE: &[MediaType] = &[
    MediaType {
        mime: "image/png",
        extensions: &["png"],
    },
    MediaType {
        mime: "image/jpeg",
        extensions: &["jpg", "jpeg"],
    },
    MediaType {
        mime: "image/gif",
        extensions: &["gif"],
    },
    MediaType {
        mime: "image/webp",
        extensions: &["webp"],
    },
    MediaType {
        mime: "image/svg+xml",
        extensions: &["svg"],
    },
    MediaType {
        mime: "image/bmp",
        extensions: &["bmp"],
    },
    MediaType {
        mime: "image/avif",
        extensions: &["avif"],
    },
    MediaType {
        mime: "application/pdf",
        extensions: &["pdf"],
    },
    MediaType {
        mime: "text/markdown",
        extensions: &["md", "markdown"],
    },
    MediaType {
        mime: "text/plain",
        extensions: &["txt"],
    },
    MediaType {
        mime: "application/msword",
        extensions: &["doc"],
    },
    MediaType {
        mime: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        extensions: &["docx"],
    },
    MediaType {
        mime: "application/vnd.ms-excel",
        extensions: &["xls"],
    },
    MediaType {
        mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        extensions: &["xlsx"],
    },
    MediaType {
        mime: "application/vnd.ms-powerpoint",
        extensions: &["ppt"],
    },
    MediaType {
        mime: "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        extensions: &["pptx"],
    },
];

/// 认不出的扩展名 → mime 的兜底。
pub const FALLBACK_MIME: &str = "application/octet-stream";

/// 认不出的 mime → 扩展名的兜底。
pub const FALLBACK_EXT: &str = "bin";

/// 去掉 mime 参数（`image/png; charset=utf-8` → `image/png`）并去空白。
///
/// **只认不带参数的形式**：调用方传进来的可能是请求头原值，也可能已经是库里的干净值。
fn mime_without_params(mime: &str) -> &str {
    mime.split(';').next().unwrap_or("").trim()
}

/// 扩展名 → mime（认不出 = [`FALLBACK_MIME`]）。前导点、大小写、空白都容错。
pub fn mime_of_ext(ext: &str) -> String {
    let ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    TABLE
        .iter()
        .find(|t| t.extensions.contains(&ext.as_str()))
        .map(|t| t.mime.to_string())
        .unwrap_or_else(|| FALLBACK_MIME.to_string())
}

/// mime → **首选**扩展名（不含点；认不出 = [`FALLBACK_EXT`]）。
pub fn ext_for_mime(mime: &str) -> &'static str {
    let mime = mime_without_params(mime);
    TABLE
        .iter()
        .find(|t| t.mime == mime)
        .and_then(|t| t.extensions.first().copied())
        .unwrap_or(FALLBACK_EXT)
}

/// 附件**落盘扩展名**（不含点）：文件名里的后缀优先，否则按 mime，再否则 [`FALLBACK_EXT`]。
///
/// 文件名必须**真的带后缀**才算数：没有点（`noext`）或点在开头（`.hidden`）都当"没后缀"，
/// 回落到 mime，否则名里那串字符会被当成扩展名写进文件名。
pub fn ext_for(filename: Option<&str>, mime: &str) -> String {
    if let Some(f) = filename
        && let Some((stem, ext)) = f.rsplit_once('.')
    {
        let ext = ext.to_lowercase();
        if !stem.is_empty() && plausible_ext(&ext) {
            return ext;
        }
    }
    ext_for_mime(mime).to_string()
}

/// `.md` 文件的**建议名**：清洗非法字符，空名 → `note.md`，缺 `.md` 后缀就补上。
pub fn md_file_name(name: &str) -> String {
    let stem = sanitize_file_stem(name);
    let mut out = if stem.is_empty() { "note".to_string() } else { stem };
    if !out.to_lowercase().ends_with(".md") {
        out.push_str(".md");
    }
    out
}

/// note 导出的文件名：`title` → 正文第一行（去 `#`）→ `note`。
pub fn note_md_file_name(title: &str, markdown: &str) -> String {
    let title = title.trim();
    let base = if !title.is_empty() {
        title
    } else {
        markdown
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("")
            .trim_start_matches('#')
            .trim()
    };
    md_file_name(base)
}

/// 文件名清洗：去控制字符、把路径/Windows 非法字符换成 `-`、压空白、去首尾点与空格、截 60 字符。
fn sanitize_file_stem(name: &str) -> String {
    let mut cleaned = String::new();
    for ch in name.chars() {
        if ch.is_control() {
            continue;
        }
        if "/\\:*?\"<>|".contains(ch) {
            cleaned.push('-');
        } else {
            cleaned.push(ch);
        }
    }
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out: String = collapsed
        .trim_matches(|c: char| c == '.' || c.is_whitespace())
        .chars()
        .take(60)
        .collect();
    let upper = out.to_ascii_uppercase();
    if matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    ) {
        out.insert(0, '_');
    }
    out
}

/// 文件名后缀最大长度与字符集（防 `../../etc/passwd` 之类），只接受纯字母数字、≤5 字符。
pub fn plausible_ext(ext: &str) -> bool {
    !ext.is_empty() && ext.len() <= 5 && ext.chars().all(|c| c.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests;
