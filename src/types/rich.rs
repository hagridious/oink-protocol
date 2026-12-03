//! note 的 canonical 内容信封（`data.content` 的形状见 `docs/contract/data/storage.md`）。
//!
//! 这里是**形状的唯一实现**：读写两侧都走它，别处不要手拼这个 JSON。

use serde_json::{Value, json};

/// 当前 note 的编辑器方言。
pub const TIPTAP_FORMAT: &str = "oink.tiptap";
/// 当前信封的 schema 版本。
pub const TIPTAP_VERSION: u64 = 1;

/// 把编辑器的 JSON 包成 canonical 信封。
pub fn envelope(value: Value) -> Value {
    json!({
        "format": TIPTAP_FORMAT,
        "version": TIPTAP_VERSION,
        "value": value,
    })
}

/// 从编辑器返回的 Tiptap JSON 字符串生成信封。JSON 非法时返回 `None`（调用方决定是否落库）。
pub fn envelope_from_tiptap_json(doc: &str) -> Option<Value> {
    serde_json::from_str(doc).ok().map(envelope)
}

/// 读信封里的 `value`，只接受当前 format + version。
pub fn tiptap_value(content: &Value) -> Option<&Value> {
    if content.get("format").and_then(Value::as_str) != Some(TIPTAP_FORMAT) {
        return None;
    }
    if content.get("version").and_then(Value::as_u64) != Some(TIPTAP_VERSION) {
        return None;
    }
    content.get("value")
}

/// 从整张卡的 `data` 读 `content.value`。
pub fn tiptap_value_from_data(data: &Value) -> Option<&Value> {
    tiptap_value(data.get("content")?)
}

/// 从 `data` 读 Tiptap JSON 字符串（给 `CardEditor` / `render_html` 用）。
pub fn tiptap_json_from_data(data: &Value) -> Option<String> {
    serde_json::to_string(tiptap_value_from_data(data)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_round_trips_the_tiptap_doc() {
        let doc = json!({ "type": "doc", "content": [{ "type": "paragraph" }] });
        let content = envelope(doc.clone());
        assert_eq!(content["format"], TIPTAP_FORMAT);
        assert_eq!(content["version"], TIPTAP_VERSION);
        assert_eq!(tiptap_value(&content), Some(&doc));
    }

    #[test]
    fn unknown_format_or_version_is_rejected() {
        let value = json!({ "type": "doc", "content": [] });
        let unknown_format = json!({ "format": "oink.lexical", "version": 1, "value": value });
        assert!(tiptap_value(&unknown_format).is_none());
        let unknown_version = json!({ "format": TIPTAP_FORMAT, "version": 2, "value": value });
        assert!(tiptap_value(&unknown_version).is_none());
    }

    #[test]
    fn data_helpers_require_the_content_key() {
        let data = json!({ "text": "x", "content": envelope(json!({ "type": "doc", "content": [] })) });
        assert!(tiptap_value_from_data(&data).is_some());
        assert!(tiptap_json_from_data(&data).is_some());
        assert!(tiptap_value_from_data(&json!({ "text": "x" })).is_none());
    }
}
