//! Card-level policies for the Markdown/content boundary.
//!
//! The codec in the parent module knows nothing about card kinds; these helpers
//! are the one place that decides which card keys receive canonical content.

use serde_json::Value;

use super::{ContentError, from_markdown, to_markdown};

fn ensure_content(content: &Value) -> Result<(), ContentError> {
    let value = crate::types::rich::tiptap_value(content)
        .ok_or_else(|| ContentError::InvalidContent("note content must be the current oink.tiptap envelope".into()))?;
    let is_doc =
        value.get("type").and_then(Value::as_str) == Some("doc") && value.get("content").is_some_and(Value::is_array);
    if !is_doc {
        return Err(ContentError::InvalidContent(
            "note content.value must be a Tiptap doc with a content array".into(),
        ));
    }
    Ok(())
}

fn has_task_marker(markdown: &str) -> bool {
    let mut fenced = false;
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let item = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "))
            .or_else(|| {
                let (number, rest) = trimmed.split_once(". ")?;
                number.chars().all(|c| c.is_ascii_digit()).then_some(rest)
            });
        if item.is_some_and(|rest| rest.starts_with("[ ] ") || rest.starts_with("[x] ") || rest.starts_with("[X] ")) {
            return true;
        }
    }
    false
}

/// Old note without `content`: fill it from `text` on read when the text has a GFM task list.
/// The fill is derived, not persisted; other legacy Markdown stays on the fallback renderer.
pub fn note_hydrate_read(data: &mut Value) {
    if crate::types::rich::tiptap_value_from_data(data).is_some() {
        return;
    }
    let Some(text) = data.get("text").and_then(Value::as_str) else {
        return;
    };
    if !has_task_marker(text) {
        return;
    }
    let Ok(content) = from_markdown(text) else {
        return;
    };
    if let Some(object) = data.as_object_mut() {
        object.insert("content".into(), content);
    }
}

/// A note being created: if it has no `content`, derive one from `text`.
/// An empty note gets an empty document so every created note starts canonical.
pub fn note_create(data: &mut Value) -> Result<(), ContentError> {
    if let Some(content) = data.get("content") {
        ensure_content(content)?;
        if let Some(text) = data.get("text")
            && !text.is_string()
        {
            return Err(ContentError::InvalidContent("note text must be a string".into()));
        }
        if data.get("text").is_none() {
            let text = to_markdown(content)?;
            data.as_object_mut()
                .ok_or_else(|| ContentError::InvalidContent("note data must be an object".into()))?
                .insert("text".into(), Value::String(text));
        }
        return Ok(());
    }
    if let Some(text) = data.get("text")
        && !text.is_string()
    {
        return Err(ContentError::InvalidContent("note text must be a string".into()));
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
/// and is left untouched after both shapes are checked.
pub fn note_patch(patch: &mut Value) -> Result<(), ContentError> {
    let object = patch
        .as_object_mut()
        .ok_or_else(|| ContentError::InvalidContent("note patch must be an object".into()))?;
    let has_text = object.contains_key("text");
    let has_content = object.contains_key("content");
    if has_text && !object.get("text").is_some_and(Value::is_string) {
        return Err(ContentError::InvalidContent("note text must be a string".into()));
    }
    if has_content {
        let content = object
            .get("content")
            .ok_or_else(|| ContentError::InvalidContent("note content is missing".into()))?;
        ensure_content(content)?;
    }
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
        let content = from_markdown("# Heading\n").unwrap();
        let mut patch = json!({ "text": "kept", "content": content });
        let before = patch.clone();
        note_patch(&mut patch).unwrap();
        assert_eq!(patch, before);
    }

    #[test]
    fn invalid_content_root_is_rejected() {
        let mut create = json!({
            "text": "kept",
            "content": { "format": "oink.tiptap", "version": 1, "value": { "type": "paragraph" } }
        });
        assert!(note_create(&mut create).is_err());
        let mut patch = json!({
            "text": "kept",
            "content": { "format": "oink.tiptap", "version": 1, "value": { "type": "doc" } }
        });
        assert!(note_patch(&mut patch).is_err());
        let mut text = json!({ "text": 7 });
        assert!(note_create(&mut text).is_err());
    }

    #[test]
    fn old_task_note_is_hydrated_on_read() {
        let mut data = json!({ "text": "- [ ] task\n  - [x] nested\n" });
        note_hydrate_read(&mut data);
        assert!(data["content"]["value"].to_string().contains("taskList"));

        let mut fenced = json!({ "text": "```md\n- [ ] code\n```\n" });
        note_hydrate_read(&mut fenced);
        assert!(fenced.get("content").is_none());

        let mut plain = json!({ "text": "plain text" });
        note_hydrate_read(&mut plain);
        assert!(plain.get("content").is_none());

        let existing = from_markdown("kept\n").unwrap();
        let mut with_content = json!({ "text": "- [ ] task", "content": existing });
        let before = with_content.clone();
        note_hydrate_read(&mut with_content);
        assert_eq!(with_content, before);
    }
}
