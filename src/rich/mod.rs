//! Markdown → canonical content, behind a format-agnostic boundary.
//!
//! Call sites (MCP tools, routes, import paths) must depend on this module, not
//! on a specific converter crate or editor. The concrete Markdown codec lives in
//! a private submodule; swapping the implementation (or adding a future block
//! format) changes this directory only.
//!
//! Contract:
//! - [`from_markdown`] returns a complete `data.content` envelope.
//! - [`to_markdown`] accepts an envelope and dispatches by its `format`.
//! - Unknown/invalid input is an explicit error; callers must refuse the write
//!   instead of persisting half-converted content.

pub mod card;
mod error;
mod normalize;
mod tiptap;

pub use error::ContentError;

use serde_json::Value;

/// One Markdown dialect/codec. Implementations own their schema normalisation;
/// callers only see an envelope in and out.
pub trait MarkdownCodec: Send + Sync {
    /// The `content.format` this codec produces.
    fn format(&self) -> &'static str;

    /// Convert Markdown into a canonical envelope.
    fn markdown_to_content(&self, markdown: &str) -> Result<Value, ContentError>;

    /// Convert a canonical envelope back to Markdown.
    fn content_to_markdown(&self, content: &Value) -> Result<String, ContentError>;
}

static TIPTAP_CODEC: tiptap::TiptapCodec = tiptap::TiptapCodec;
static CODECS: [&'static dyn MarkdownCodec; 1] = [&TIPTAP_CODEC];

fn codec_for_format(format: &str) -> Option<&'static dyn MarkdownCodec> {
    CODECS.iter().copied().find(|codec| codec.format() == format)
}

fn default_codec() -> &'static dyn MarkdownCodec {
    CODECS[0]
}

/// Convert Markdown using the default codec. The returned value is the complete
/// `content` envelope (`format`, `version`, `value`).
pub fn from_markdown(markdown: &str) -> Result<Value, ContentError> {
    default_codec().markdown_to_content(markdown)
}

/// Convert a canonical envelope back to Markdown. Dispatches on `content.format`;
/// an unknown format is an error, never a silent fallback.
pub fn to_markdown(content: &Value) -> Result<String, ContentError> {
    let format = content
        .get("format")
        .and_then(Value::as_str)
        .ok_or_else(|| ContentError::InvalidContent("content.format is missing".into()))?;
    let codec = codec_for_format(format).ok_or_else(|| ContentError::UnsupportedFormat(format.to_string()))?;
    codec.content_to_markdown(content)
}

/// 翻转 bare Tiptap 文档里第 `index` 个 `taskItem` 的 `checked`，并把结果包成 canonical 信封 +
/// 新的 Markdown 缓存。`index` 按**文档序**（父任务先于子任务），与卡面渲染出的复选框顺序一致。
///
/// 这是 note 展示态“直接点复选框”的唯一写核心：客户端只报 DOM 序号，不自己改 JSON、
/// 也不自己序列化 Markdown（唯一转换器仍在 [`to_markdown`]）。
pub fn toggle_task(doc: &Value, index: usize) -> Result<(Value, String), ContentError> {
    if doc.get("type").and_then(Value::as_str) != Some("doc") {
        return Err(ContentError::InvalidContent(
            "document root must be `type: \"doc\"`".into(),
        ));
    }
    let mut doc = doc.clone();
    let mut seen = 0usize;
    if !toggle_task_in(&mut doc, index, &mut seen) {
        return Err(ContentError::InvalidContent(format!(
            "no task item at index {index} (the document has {seen})"
        )));
    }
    let content = crate::types::rich::envelope(doc);
    let text = to_markdown(&content)?;
    Ok((content, text))
}

fn toggle_task_in(node: &mut Value, target: usize, seen: &mut usize) -> bool {
    let Some(object) = node.as_object_mut() else {
        return false;
    };
    if object.get("type").and_then(Value::as_str) == Some("taskItem") {
        if *seen == target {
            let checked = object
                .get("attrs")
                .and_then(|attrs| attrs.get("checked"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let attrs = object.entry("attrs").or_insert_with(|| serde_json::json!({}));
            if !attrs.is_object() {
                *attrs = serde_json::json!({});
            }
            if let Some(attrs) = attrs.as_object_mut() {
                attrs.insert("checked".to_string(), serde_json::json!(!checked));
            }
            return true;
        }
        *seen += 1;
    }
    if let Some(children) = object.get_mut("content").and_then(Value::as_array_mut) {
        for child in children {
            if toggle_task_in(child, target, seen) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn task_doc() -> Value {
        json!({
            "type": "doc",
            "content": [{
                "type": "taskList",
                "content": [
                    { "type": "taskItem", "attrs": { "checked": false }, "content": [
                        { "type": "paragraph", "content": [{ "type": "text", "text": "one" }] }
                    ]},
                    { "type": "taskItem", "attrs": { "checked": true }, "content": [
                        { "type": "paragraph", "content": [{ "type": "text", "text": "two" }] },
                        { "type": "taskList", "content": [
                            { "type": "taskItem", "attrs": { "checked": false }, "content": [
                                { "type": "paragraph", "content": [{ "type": "text", "text": "nested" }] }
                            ]}
                        ]}
                    ]}
                ]
            }]
        })
    }

    /// 文档序 = 父任务在前、子任务在后，与卡面复选框的 DOM 序一致。
    #[test]
    fn toggles_the_nth_task_in_document_order() {
        let (content, text) = toggle_task(&task_doc(), 0).expect("toggle");
        assert_eq!(content["value"]["content"][0]["content"][0]["attrs"]["checked"], true);
        assert!(text.contains("- [x] one"), "{text}");
        assert!(text.contains("- [ ] nested"), "{text}");

        let (content, text) = toggle_task(&task_doc(), 2).expect("toggle nested");
        assert_eq!(
            content["value"]["content"][0]["content"][1]["content"][1]["content"][0]["attrs"]["checked"],
            true
        );
        assert!(text.contains("- [x] nested"), "{text}");
    }

    #[test]
    fn out_of_range_and_non_task_documents_are_errors() {
        assert!(toggle_task(&task_doc(), 3).is_err());
        let text = json!({ "type": "doc", "content": [{ "type": "paragraph" }] });
        assert!(toggle_task(&text, 0).is_err());
        assert!(toggle_task(&json!({ "type": "paragraph" }), 0).is_err());
    }
}
