//! Card-level policies for the Markdown/content boundary.
//!
//! The codec in the parent module knows nothing about card kinds; these helpers
//! are the one place that decides which card keys receive canonical content.

use serde_json::Value;

use super::{ContentError, from_markdown, to_markdown};

/// A note being created: if it has no `content`, derive one from `text`.
/// An empty note gets an empty document so every created note starts canonical.
pub fn note_create(data: &mut Value) -> Result<(), ContentError> {
    if let Some(content) = data.get("content") {
        if data.get("text").is_none() {
            let text = to_markdown(content)?;
            data.as_object_mut()
                .ok_or_else(|| ContentError::InvalidContent("note data must be an object".into()))?
                .insert("text".into(), Value::String(text));
        }
        return Ok(());
    }
    let text = data.get("text").and_then(Value::as_str).unwrap_or("");
    let content = from_markdown(text)?;
    let object = data
        .as_object_mut()
        .ok_or_else(|| ContentError::InvalidContent("note data must be an object".into()))?;
    object.insert("content".into(), content);
    if object.get("text").and_then(Value::as_str).is_none() {
        object.insert("text".into(), Value::String(String::new()));
    }
    Ok(())
}

/// A note patch: Markdown-only writes replace `content`; content-only writes
/// regenerate the Markdown cache. Writing both is the caller's explicit pairing
/// and is left untouched.
pub fn note_patch(patch: &mut Value) -> Result<(), ContentError> {
    let object = patch
        .as_object_mut()
        .ok_or_else(|| ContentError::InvalidContent("note patch must be an object".into()))?;
    let has_text = object.contains_key("text");
    let has_content = object.contains_key("content");
    if has_text && !has_content {
        let text = object
            .get("text")
            .and_then(Value::as_str)
            .ok_or_else(|| ContentError::InvalidContent("note text must be a string".into()))?;
        let content = from_markdown(text)?;
        object.insert("content".into(), content);
    } else if has_content && !has_text {
        let content = object
            .get("content")
            .cloned()
            .ok_or_else(|| ContentError::InvalidContent("note content is missing".into()))?;
        let text = to_markdown(&content)?;
        object.insert("text".into(), Value::String(text));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn create_derives_content_from_text() {
        let mut data = json!({ "text": "hello **world**" });
        note_create(&mut data).unwrap();
        assert_eq!(data["content"]["format"], crate::types::rich::TIPTAP_FORMAT);
        assert!(data["content"]["value"].to_string().contains("bold"));
    }

    #[test]
    fn create_empty_note_still_gets_content() {
        let mut data = json!({});
        note_create(&mut data).unwrap();
        assert_eq!(data["content"]["value"]["type"], "doc");
    }

    #[test]
    fn text_patch_replaces_content() {
        let mut patch = json!({ "text": "new" });
        note_patch(&mut patch).unwrap();
        assert!(patch["content"]["value"].to_string().contains("new"));
    }

    #[test]
    fn content_patch_derives_markdown() {
        let content = from_markdown("# Hi\n").unwrap();
        let mut patch = json!({ "content": content });
        note_patch(&mut patch).unwrap();
        assert!(patch["text"].as_str().unwrap().contains("# Hi"));
    }

    #[test]
    fn paired_patch_is_left_alone() {
        let mut patch = json!({ "text": "kept", "content": { "format": "oink.tiptap", "version": 1, "value": {} } });
        let before = patch.clone();
        note_patch(&mut patch).unwrap();
        assert_eq!(patch, before);
    }
}
