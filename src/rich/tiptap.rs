//! Tiptap/ProseMirror Markdown codec.
//!
//! This is the **only** module that names `tiptap-rusty-markdown`. If the
//! converter or the editor format changes, replace this adapter (and
//! `normalize.rs`); call sites use `oink_protocol::rich`.

use serde_json::Value;
use tiptap_rusty_markdown::{
    Document, HtmlPolicy, ParseOptions, from_markdown_with, to_markdown as markdown_from_document,
};

use super::ContentError;
use super::MarkdownCodec;
use super::normalize::normalize_document;

pub(super) struct TiptapCodec;

impl MarkdownCodec for TiptapCodec {
    fn format(&self) -> &'static str {
        crate::types::rich::TIPTAP_FORMAT
    }

    fn markdown_to_content(&self, markdown: &str) -> Result<Value, ContentError> {
        let options = ParseOptions {
            gfm: true,
            html: HtmlPolicy::Text,
            ..ParseOptions::default()
        };
        let markdown = card_markdown(markdown);
        let document = from_markdown_with(&markdown, &options);
        let value = document
            .to_value()
            .map_err(|error| ContentError::Conversion(error.to_string()))?;
        let value = normalize_document(value)?;
        Ok(crate::types::rich::envelope(value))
    }

    fn content_to_markdown(&self, content: &Value) -> Result<String, ContentError> {
        let value = crate::types::rich::tiptap_value(content)
            .ok_or_else(|| ContentError::InvalidContent("content.value is not a Tiptap document".into()))?;
        let document =
            Document::from_value(value.clone()).map_err(|error| ContentError::InvalidContent(error.to_string()))?;
        Ok(markdown_from_document(&document))
    }
}

/// Oink card Markdown uses **hard breaks** for a single newline (the same rule as
/// `oink-canvas/ui/src/markdown.rs` `render_card`). CommonMark's soft break would otherwise collapse a
/// note's line breaks the moment its Markdown is converted to content. Add the
/// two-space hard-break marker between adjacent non-empty lines, while leaving
/// fenced/indented code, tables and thematic breaks alone.
fn card_markdown(markdown: &str) -> String {
    let lines: Vec<&str> = markdown.split('\n').collect();
    let mut out = String::with_capacity(markdown.len() + lines.len() * 2);
    let mut fenced = false;
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            out.push_str(line);
        } else if fenced
            || line.trim().is_empty()
            || line.contains('|')
            || line.starts_with("    ")
            || matches!(line.trim(), "---" | "***" | "___")
            || list_marker(line)
            || lines.get(index + 1).is_some_and(|next| list_marker(next))
        {
            out.push_str(line);
        } else {
            let next_is_text = lines
                .get(index + 1)
                .is_some_and(|next| !next.trim().is_empty() && !next.contains('|'));
            out.push_str(line.trim_end());
            if next_is_text {
                out.push_str("  ");
            }
        }
        if index + 1 < lines.len() {
            out.push('\n');
        }
    }
    out
}

/// A Markdown list item starts a new block; the newline before it is not a soft
/// break inside the previous item. Keeping it untouched avoids a trailing
/// `hardBreak` at the end of a converted list item.
fn list_marker(line: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
        return true;
    }
    let mut chars = trimmed.chars();
    let mut digits = 0;
    while chars.clone().next().is_some_and(|c| c.is_ascii_digit()) {
        chars.next();
        digits += 1;
    }
    digits > 0 && chars.next() == Some('.') && chars.next() == Some(' ')
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn content(markdown: &str) -> Value {
        TiptapCodec.markdown_to_content(markdown).expect("convert")
    }

    #[test]
    fn wraps_the_document_in_the_envelope() {
        let value = content("# Hi\n\nSome **bold** and a [link](https://example.com).\n");
        assert_eq!(value["format"], crate::types::rich::TIPTAP_FORMAT);
        assert_eq!(value["version"], crate::types::rich::TIPTAP_VERSION);
        assert_eq!(value["value"]["type"], "doc");
        let text = value.to_string();
        assert!(text.contains("heading"));
        assert!(text.contains("bold"));
        assert!(text.contains("https://example.com"));
    }

    #[test]
    fn task_lists_keep_checked_state_and_nesting() {
        let value = content("- [x] done\n- [ ] later\n  - [x] nested\n");
        let text = value.to_string();
        assert!(text.contains("taskList"), "{text}");
        assert!(text.contains("taskItem"), "{text}");
        assert!(text.contains("\"checked\":true"), "{text}");
        assert!(text.contains("\"checked\":false"), "{text}");
        assert!(text.contains("nested"), "{text}");

        let markdown = TiptapCodec.content_to_markdown(&value).expect("serialize");
        assert!(markdown.contains("- [x] done"), "{markdown}");
        assert!(markdown.contains("- [ ] later"), "{markdown}");
        assert!(
            markdown
                .lines()
                .any(|line| line.trim_start().starts_with("- [x] nested")),
            "{markdown}"
        );
    }

    #[test]
    fn images_degrade_to_alt_text() {
        let value = content("![diagram](https://example.com/a.png)\n");
        let text = value.to_string();
        assert!(!text.contains("\"image\""), "{text}");
        assert!(text.contains("diagram"), "{text}");
    }

    #[test]
    fn horizontal_rules_are_dropped() {
        let value = content("before\n\n---\n\nafter\n");
        let text = value.to_string();
        assert!(!text.contains("horizontalRule"), "{text}");
        assert!(text.contains("before"), "{text}");
        assert!(text.contains("after"), "{text}");
    }

    #[test]
    fn tables_are_kept() {
        let value = content("| a | b |\n|---|---|\n| 1 | 2 |\n");
        let text = value.to_string();
        assert!(text.contains("\"table\""), "{text}");
        assert!(text.contains("tableHeader"), "{text}");
        assert!(text.contains("tableCell"), "{text}");
    }

    #[test]
    fn lists_do_not_gain_trailing_hard_breaks() {
        let value = content("- alpha\n- beta\n");
        let text = value.to_string();
        assert!(text.contains("bulletList"), "{text}");
        assert!(text.contains("alpha"), "{text}");
        assert!(text.contains("beta"), "{text}");
        assert!(!text.contains("hardBreak"), "{text}");
    }

    #[test]
    fn ordered_lists_keep_tiptaps_default_start() {
        let value = content("1. alpha\n2. beta\n");
        let text = value.to_string();
        assert!(text.contains("orderedList"), "{text}");
        assert!(text.contains("\"start\":1"), "{text}");
    }

    #[test]
    fn a_single_newline_becomes_a_hard_break() {
        let value = content("first line\nsecond line\n");
        let text = value.to_string();
        assert!(text.contains("hardBreak"), "{text}");
        assert!(text.contains("first line"), "{text}");
        assert!(text.contains("second line"), "{text}");
    }

    #[test]
    fn fenced_code_keeps_its_newlines_without_hard_breaks() {
        let value = content("```rust\nfn main() {\n    one();\n}\n```\n");
        let text = value.to_string();
        assert!(text.contains("codeBlock"), "{text}");
        assert!(!text.contains("hardBreak"), "{text}");
        assert!(text.contains("fn main()"), "{text}");
    }

    #[test]
    fn content_round_trips_through_markdown() {
        let value = content("# Hi\n\nSome **bold** text.\n");
        let markdown = TiptapCodec.content_to_markdown(&value).expect("to markdown");
        assert!(markdown.contains("# Hi"), "{markdown}");
        assert!(markdown.contains("**bold**"), "{markdown}");
    }

    #[test]
    fn unknown_content_format_is_an_error() {
        let error = crate::rich::to_markdown(&json!({
            "format": "oink.unknown",
            "version": 1,
            "value": {}
        }))
        .unwrap_err();
        assert!(matches!(error, ContentError::UnsupportedFormat(_)));
    }
}
