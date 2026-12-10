//! Normalize converter output to the exact Tiptap schema Oink runs.
//!
//! The Markdown converter intentionally supports a wider GFM surface than the
//! card editor (images, horizontal rules). This module maps those to Oink's
//! schema; task lists are already canonical and are preserved (including nesting).

use serde_json::{Map, Value, json};

use super::ContentError;

/// The only entry point: validate the root and normalize every block.
pub(super) fn normalize_document(mut document: Value) -> Result<Value, ContentError> {
    let object = document
        .as_object_mut()
        .ok_or_else(|| ContentError::InvalidMarkdown("document is not a JSON object".into()))?;
    if object.get("type").and_then(Value::as_str) != Some("doc") {
        return Err(ContentError::InvalidMarkdown(
            "document root must be `type: \"doc\"`".into(),
        ));
    }
    let content = object.remove("content").unwrap_or_else(|| json!([]));
    let mut blocks = normalize_blocks(content)?;
    if blocks.is_empty() {
        blocks.push(json!({ "type": "paragraph" }));
    }
    Ok(json!({ "type": "doc", "content": blocks }))
}

fn normalize_blocks(value: Value) -> Result<Vec<Value>, ContentError> {
    let Value::Array(items) = value else {
        return Err(ContentError::InvalidMarkdown("node content must be an array".into()));
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.extend(normalize_block(item)?);
    }
    Ok(out)
}

fn normalize_block(node: Value) -> Result<Vec<Value>, ContentError> {
    let kind = node
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| ContentError::InvalidMarkdown("node is missing `type`".into()))?
        .to_string();
    match kind.as_str() {
        "horizontalRule" => Ok(Vec::new()),
        "image" => image_to_paragraph(&node),
        "taskList" => normalize_task_list(node),
        "paragraph" | "heading" => normalize_inline_container(node, &kind),
        "blockquote" => normalize_blockquote(node),
        "bulletList" | "orderedList" => normalize_list(node, &kind),
        "listItem" => normalize_list_item(node).map(|item| vec![item]),
        "codeBlock" => normalize_code_block(node),
        "table" => normalize_table(node),
        "tableRow" | "tableHeader" | "tableCell" => Err(ContentError::UnsupportedNode(kind)),
        other => Err(ContentError::UnsupportedNode(other.to_string())),
    }
}

fn normalize_inline_container(mut node: Value, kind: &str) -> Result<Vec<Value>, ContentError> {
    if kind == "heading" {
        let level = node
            .get("attrs")
            .and_then(|attrs| attrs.get("level"))
            .and_then(Value::as_u64)
            .filter(|level| (1..=6).contains(level))
            .ok_or_else(|| ContentError::UnsupportedNode("heading without a valid level".into()))?;
        set_attrs(&mut node, json!({ "level": level }))?;
    } else {
        remove_attrs(&mut node)?;
    }
    let content = normalize_inline(take_content(&mut node)?)?;
    set_content(&mut node, Value::Array(content))?;
    Ok(vec![node])
}

fn normalize_blockquote(mut node: Value) -> Result<Vec<Value>, ContentError> {
    let blocks = normalize_blocks(take_content(&mut node)?)?;
    if blocks.is_empty() {
        return Ok(Vec::new());
    }
    remove_attrs(&mut node)?;
    set_content(&mut node, Value::Array(blocks))?;
    Ok(vec![node])
}

fn normalize_list(mut node: Value, kind: &str) -> Result<Vec<Value>, ContentError> {
    if kind == "orderedList" {
        // Tiptap always serializes the default start as 1; keep the same shape
        // so server-generated content and `getJSON()` are structurally equal.
        let start = node
            .get("attrs")
            .and_then(|attrs| attrs.get("start"))
            .and_then(Value::as_u64)
            .filter(|start| *start > 0)
            .unwrap_or(1);
        set_attrs(&mut node, json!({ "start": start }))?;
    } else {
        remove_attrs(&mut node)?;
    }
    let items = take_content(&mut node)?;
    let Value::Array(items) = items else {
        return Err(ContentError::InvalidMarkdown("list content must be an array".into()));
    };
    let mut normalized = Vec::with_capacity(items.len());
    for item in items {
        if item.get("type").and_then(Value::as_str) != Some("listItem") {
            return Err(ContentError::UnsupportedNode("list child must be `listItem`".into()));
        }
        normalized.push(normalize_list_item(item)?);
    }
    if normalized.is_empty() {
        return Ok(Vec::new());
    }
    set_content(&mut node, Value::Array(normalized))?;
    Ok(vec![node])
}

fn normalize_list_item(mut item: Value) -> Result<Value, ContentError> {
    let blocks = ensure_first_paragraph(normalize_blocks(take_content(&mut item)?)?);
    remove_attrs(&mut item)?;
    set_content(&mut item, Value::Array(blocks))?;
    Ok(item)
}

fn normalize_task_list(mut node: Value) -> Result<Vec<Value>, ContentError> {
    let items = take_content(&mut node)?;
    let Value::Array(items) = items else {
        return Err(ContentError::InvalidMarkdown(
            "task list content must be an array".into(),
        ));
    };
    let mut normalized = Vec::with_capacity(items.len());
    for mut item in items {
        if item.get("type").and_then(Value::as_str) != Some("taskItem") {
            return Err(ContentError::UnsupportedNode(
                "task list child must be `taskItem`".into(),
            ));
        }
        let checked = item
            .get("attrs")
            .and_then(|attrs| attrs.get("checked"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let blocks = ensure_first_paragraph(normalize_blocks(take_content(&mut item)?)?);
        set_content(&mut item, Value::Array(blocks))?;
        set_attrs(&mut item, json!({ "checked": checked }))?;
        normalized.push(item);
    }
    if normalized.is_empty() {
        return Ok(Vec::new());
    }
    set_content(&mut node, Value::Array(normalized))?;
    Ok(vec![node])
}

fn normalize_code_block(mut node: Value) -> Result<Vec<Value>, ContentError> {
    let language = node
        .get("attrs")
        .and_then(|attrs| attrs.get("language"))
        .and_then(Value::as_str)
        .filter(|language| !language.is_empty())
        .map(str::to_string);
    if let Some(language) = language {
        set_attrs(&mut node, json!({ "language": language }))?;
    } else {
        remove_attrs(&mut node)?;
    }
    let content = take_content(&mut node)?;
    let content = match content {
        Value::Array(items) => Value::Array(items),
        Value::Null => json!([]),
        _ => return Err(ContentError::InvalidMarkdown("code block content must be text".into())),
    };
    set_content(&mut node, content)?;
    Ok(vec![node])
}

fn normalize_table(mut node: Value) -> Result<Vec<Value>, ContentError> {
    remove_attrs(&mut node)?;
    let rows = take_content(&mut node)?;
    let Value::Array(rows) = rows else {
        return Err(ContentError::InvalidMarkdown("table content must be an array".into()));
    };
    let mut normalized_rows = Vec::with_capacity(rows.len());
    for row in rows {
        if row.get("type").and_then(Value::as_str) != Some("tableRow") {
            return Err(ContentError::UnsupportedNode("table child must be `tableRow`".into()));
        }
        let mut row = row;
        remove_attrs(&mut row)?;
        let cells = take_content(&mut row)?;
        let Value::Array(cells) = cells else {
            return Err(ContentError::InvalidMarkdown(
                "table row content must be an array".into(),
            ));
        };
        let mut normalized_cells = Vec::with_capacity(cells.len());
        for cell in cells {
            let kind = cell.get("type").and_then(Value::as_str);
            if !matches!(kind, Some("tableHeader" | "tableCell")) {
                return Err(ContentError::UnsupportedNode(
                    "table row child must be `tableHeader` or `tableCell`".into(),
                ));
            }
            let mut cell = cell;
            sanitize_table_cell_attrs(&mut cell)?;
            let blocks = ensure_first_paragraph(normalize_blocks(take_content(&mut cell)?)?);
            set_content(&mut cell, Value::Array(blocks))?;
            normalized_cells.push(cell);
        }
        set_content(&mut row, Value::Array(normalized_cells))?;
        normalized_rows.push(row);
    }
    if normalized_rows.is_empty() {
        return Ok(Vec::new());
    }
    set_content(&mut node, Value::Array(normalized_rows))?;
    Ok(vec![node])
}

fn normalize_inline(value: Value) -> Result<Vec<Value>, ContentError> {
    let Value::Array(items) = value else {
        return Err(ContentError::InvalidMarkdown("inline content must be an array".into()));
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let kind = item
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| ContentError::InvalidMarkdown("inline node is missing `type`".into()))?;
        match kind {
            "text" => {
                let text = item
                    .get("text")
                    .and_then(Value::as_str)
                    .ok_or_else(|| ContentError::InvalidMarkdown("text node is missing `text`".into()))?;
                let mut node = Map::new();
                node.insert("type".into(), Value::String("text".into()));
                node.insert("text".into(), Value::String(text.to_string()));
                if let Some(marks) = normalize_marks(item.get("marks"))? {
                    node.insert("marks".into(), Value::Array(marks));
                }
                out.push(Value::Object(node));
            }
            "hardBreak" => out.push(json!({ "type": "hardBreak" })),
            "image" => {
                if let Some(alt) = image_alt(&item) {
                    out.push(json!({ "type": "text", "text": alt }));
                }
            }
            other => return Err(ContentError::UnsupportedNode(other.to_string())),
        }
    }
    Ok(out)
}

fn normalize_marks(marks: Option<&Value>) -> Result<Option<Vec<Value>>, ContentError> {
    let Some(marks) = marks else { return Ok(None) };
    let Value::Array(marks) = marks else {
        return Err(ContentError::InvalidMarkdown("marks must be an array".into()));
    };
    let mut out = Vec::new();
    for mark in marks {
        let kind = mark
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| ContentError::InvalidMarkdown("mark is missing `type`".into()))?;
        match kind {
            "bold" | "italic" | "strike" | "code" => out.push(json!({ "type": kind })),
            "link" => {
                let Some(href) = mark
                    .get("attrs")
                    .and_then(|attrs| attrs.get("href"))
                    .and_then(Value::as_str)
                else {
                    continue;
                };
                if allowed_link(href) {
                    out.push(json!({ "type": "link", "attrs": { "href": href } }));
                }
            }
            // Oink's schema has no other marks; dropping them is safer than
            // persisting a mark Tiptap will silently ignore.
            _ => {}
        }
    }
    Ok((!out.is_empty()).then_some(out))
}

fn image_to_paragraph(node: &Value) -> Result<Vec<Value>, ContentError> {
    let Some(alt) = image_alt(node) else {
        return Ok(Vec::new());
    };
    Ok(vec![json!({
        "type": "paragraph",
        "content": [{ "type": "text", "text": alt }],
    })])
}

fn image_alt(node: &Value) -> Option<String> {
    node.get("attrs")
        .and_then(|attrs| attrs.get("alt"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|alt| !alt.is_empty())
        .map(str::to_string)
}

fn ensure_first_paragraph(mut blocks: Vec<Value>) -> Vec<Value> {
    if blocks
        .first()
        .and_then(|block| block.get("type"))
        .and_then(Value::as_str)
        != Some("paragraph")
    {
        blocks.insert(0, json!({ "type": "paragraph" }));
    }
    blocks
}

fn allowed_link(href: &str) -> bool {
    let href = href.trim().to_ascii_lowercase();
    href.starts_with("http://") || href.starts_with("https://") || href.starts_with("mailto:")
}

fn sanitize_table_cell_attrs(cell: &mut Value) -> Result<(), ContentError> {
    let Some(attrs) = cell.get("attrs") else {
        return Ok(());
    };
    let Some(attrs) = attrs.as_object() else {
        remove_attrs(cell)?;
        return Ok(());
    };
    let mut kept = Map::new();
    if let Some(colspan) = attrs.get("colspan").and_then(Value::as_u64).filter(|n| *n > 0) {
        kept.insert("colspan".into(), json!(colspan));
    }
    if let Some(rowspan) = attrs.get("rowspan").and_then(Value::as_u64).filter(|n| *n > 0) {
        kept.insert("rowspan".into(), json!(rowspan));
    }
    if let Some(colwidth) = attrs.get("colwidth").filter(|value| value.is_array()) {
        kept.insert("colwidth".into(), colwidth.clone());
    }
    if kept.is_empty() {
        remove_attrs(cell)?;
    } else {
        set_attrs(cell, Value::Object(kept))?;
    }
    Ok(())
}

fn take_content(node: &mut Value) -> Result<Value, ContentError> {
    let object = node
        .as_object_mut()
        .ok_or_else(|| ContentError::InvalidMarkdown("node is not an object".into()))?;
    Ok(object.remove("content").unwrap_or_else(|| json!([])))
}

fn set_content(node: &mut Value, content: Value) -> Result<(), ContentError> {
    let object = node
        .as_object_mut()
        .ok_or_else(|| ContentError::InvalidMarkdown("node is not an object".into()))?;
    object.insert("content".into(), content);
    Ok(())
}

fn set_attrs(node: &mut Value, attrs: Value) -> Result<(), ContentError> {
    let object = node
        .as_object_mut()
        .ok_or_else(|| ContentError::InvalidMarkdown("node is not an object".into()))?;
    object.insert("attrs".into(), attrs);
    Ok(())
}

fn remove_attrs(node: &mut Value) -> Result<(), ContentError> {
    let object = node
        .as_object_mut()
        .ok_or_else(|| ContentError::InvalidMarkdown("node is not an object".into()))?;
    object.remove("attrs");
    Ok(())
}
