//! Host-owned `auto` poster: what an extension card shows when no plugin is running.
//! `model` and `svg` are pure; the poster cache key is built from their inputs.

use std::collections::HashSet;

use serde_json::Value;

use crate::ext::model::Ui;
use crate::types::{Card, ext_kind_parts};

/// One poster body (the PUT contract) is at most 1 MiB.
pub const MAX_POSTER_BYTES: usize = 1024 * 1024;

/// Leading payload values shown under the kind label.
pub const MAX_LINES: usize = 3;
/// Longest shown value, in characters; longer values keep [`MAX_LINE_CHARS`] plus `…`.
pub const MAX_LINE_CHARS: usize = 80;
/// Longest shown title, in characters; longer titles keep this plus `…`.
pub const MAX_TITLE_CHARS: usize = 48;

const PAD: f64 = 16.0;
const KIND_SIZE: f64 = 11.0;
const TITLE_SIZE: f64 = 15.0;
const LINE_SIZE: f64 = 12.0;
const KIND_BASELINE: f64 = PAD + KIND_SIZE;
const TITLE_BASELINE: f64 = KIND_BASELINE + 21.0;
const LINES_BASELINE: f64 = TITLE_BASELINE + 22.0;
const LINE_GAP: f64 = 18.0;
/// SVG text is drawn outside the page font stack; this is the fallback when the theme has none.
const FALLBACK_FONT: &str = "system-ui, -apple-system, 'Segoe UI', sans-serif";

pub const PNG_MIME: &str = "image/png";
pub const SVG_MIME: &str = "image/svg+xml";

/// Poster tier; also the `level` segment of the cache key. `capture` has no producer yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PosterLevel {
    Auto,
    Snapshot,
    Capture,
}

impl PosterLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Snapshot => "snapshot",
            Self::Capture => "capture",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "auto" => Some(Self::Auto),
            "snapshot" => Some(Self::Snapshot),
            "capture" => Some(Self::Capture),
            _ => None,
        }
    }

    /// A PNG can only be a host capture; every stored SVG is a plugin snapshot.
    pub fn from_bytes(bytes: &[u8]) -> Self {
        if is_png(bytes) { Self::Capture } else { Self::Snapshot }
    }
}

pub fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x89PNG\r\n\x1a\n")
}

/// Accepted SVG poster: an `<svg` root and no `<script` anywhere.
pub fn is_svg(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let trimmed = text.trim_start_matches('\u{feff}').trim_start();
    trimmed.starts_with("<svg") && !text.to_ascii_lowercase().contains("<script")
}

pub fn mime_of(bytes: &[u8]) -> Option<&'static str> {
    if is_png(bytes) {
        Some(PNG_MIME)
    } else if is_svg(bytes) {
        Some(SVG_MIME)
    } else {
        None
    }
}

/// The card-type facts the poster needs, independent of how the host stores them.
pub struct PosterSource<'a> {
    /// Card type name: heading fallback and the kind label.
    pub type_name: &'a str,
    /// Payload path of the title field (`payload.<key>`), when the card type declares one.
    pub title_path: Option<&'a str>,
    pub schema: Option<&'a Value>,
    pub ui: Option<&'a Ui>,
}

/// Everything the host needs to lay out one poster; no I/O, no store access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PosterModel {
    pub title: String,
    pub kind_label: String,
    pub lines: Vec<String>,
    /// Card colour token or `#rrggbb`; `None` = the theme accent.
    pub accent: Option<String>,
}

/// Concrete colours for standalone SVG (`<img>` cannot resolve CSS variables).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PosterTheme {
    pub mode: String,
    pub surface: String,
    pub text: String,
    pub text_muted: String,
    pub border: String,
    pub accent: String,
    pub font_family: String,
}

impl PosterTheme {
    /// Read the bundle produced by [`crate::extensions::theme_bundle`]; `None` when a colour is missing.
    pub fn from_bundle(bundle: &Value) -> Option<Self> {
        let read = |key: &str| {
            bundle
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_string()
        };
        let theme = Self {
            mode: read("mode"),
            surface: read("surface"),
            text: read("text"),
            text_muted: read("textMuted"),
            border: read("border"),
            accent: read("accent"),
            font_family: read("fontFamily"),
        };
        let complete = !theme.mode.is_empty()
            && !theme.surface.is_empty()
            && !theme.text.is_empty()
            && !theme.text_muted.is_empty()
            && !theme.border.is_empty()
            && !theme.accent.is_empty();
        complete.then_some(theme)
    }

    /// Last resort when computed styles are unavailable; `currentColor` is black in a standalone SVG.
    pub fn fallback() -> Self {
        Self {
            mode: "light".to_string(),
            surface: "transparent".to_string(),
            text: "currentColor".to_string(),
            text_muted: "currentColor".to_string(),
            border: "transparent".to_string(),
            accent: "currentColor".to_string(),
            font_family: String::new(),
        }
    }
}

/// Build the poster model from the card and its card type (`None` = extension gone).
pub fn model(card: &Card, source: Option<PosterSource<'_>>) -> PosterModel {
    let Some(source) = source else {
        // Uninstalled: no schema, no title path. Show the type id and whatever scalar values the
        // payload still has, so the card stays readable until the extension is installed again.
        let label = kind_fallback(card);
        return PosterModel {
            title: label.clone(),
            kind_label: label,
            lines: generic_lines(card.data.get("payload").unwrap_or(&Value::Null)),
            accent: card.color.clone(),
        };
    };
    let payload = card.data.get("payload").unwrap_or(&Value::Null);
    let title = payload_at(payload, source.title_path)
        .filter(|text| !text.trim().is_empty())
        .map(|text| text.trim().to_string())
        .unwrap_or_else(|| source.type_name.to_string());
    PosterModel {
        title: truncate(&title, MAX_TITLE_CHARS),
        kind_label: source.type_name.to_string(),
        lines: lines_for(payload, &source),
        accent: card.color.clone(),
    }
}

/// Schema-less fallback: the first scalars in canonical (key-sorted) payload order.
fn generic_lines(payload: &Value) -> Vec<String> {
    let Some(map) = payload.as_object() else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    for value in map.values() {
        if lines.len() == MAX_LINES {
            break;
        }
        if let Some(line) = scalar_line(value) {
            lines.push(line);
        }
    }
    lines
}

/// Read a `payload.a.b` path; only the title path uses it.
fn payload_at(payload: &Value, path: Option<&str>) -> Option<String> {
    let node = crate::ext::abi::payload_path(payload, path?)?;
    Some(node.as_str().unwrap_or_default().to_string())
}

fn kind_fallback(card: &Card) -> String {
    let raw = card.kind.as_str();
    ext_kind_parts(raw)
        .map(|(_, card_type)| card_type.to_string())
        .unwrap_or_else(|| raw.to_string())
}

/// `ui.order` first (the author's reading order), then the remaining schema properties.
fn lines_for(payload: &Value, source: &PosterSource<'_>) -> Vec<String> {
    let Some(properties) = source
        .schema
        .and_then(|schema| schema.get("properties"))
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    let title_key = source
        .title_path
        .and_then(|path| path.strip_prefix("payload."))
        .and_then(|rest| rest.split('.').next());
    let hidden: HashSet<&str> = source
        .ui
        .map(|ui| ui.hidden.iter().map(String::as_str).collect())
        .unwrap_or_default();
    let mut keys: Vec<&str> = Vec::new();
    if let Some(ui) = source.ui {
        for key in &ui.order {
            if properties.contains_key(key) && !keys.contains(&key.as_str()) {
                keys.push(key);
            }
        }
    }
    for key in properties.keys() {
        if !keys.contains(&key.as_str()) {
            keys.push(key);
        }
    }
    let mut lines = Vec::new();
    for key in keys {
        if lines.len() == MAX_LINES {
            break;
        }
        if Some(key) == title_key || hidden.contains(key) {
            continue;
        }
        let Some(line) = payload.get(key).and_then(scalar_line) else {
            continue;
        };
        lines.push(line);
    }
    lines
}

/// One display line per scalar value; booleans stay out because they read as noise without their key.
fn scalar_line(value: &Value) -> Option<String> {
    let text = match value {
        Value::String(text) => text.trim().to_string(),
        Value::Number(number) => number
            .to_string()
            .strip_suffix(".0")
            .map(str::to_string)
            .unwrap_or_else(|| number.to_string()),
        _ => return None,
    };
    if text.is_empty() {
        return None;
    }
    Some(truncate(&text, MAX_LINE_CHARS))
}

fn truncate(text: &str, max: usize) -> String {
    let mut out: String = text.chars().take(max).collect();
    if text.chars().count() > max {
        out.push('…');
    }
    out
}

/// Deterministic for identical inputs; the cache key depends on it.
pub fn svg(model: &PosterModel, theme: &PosterTheme, width: f64, height: f64) -> String {
    let w = width.max(1.0).round();
    let h = height.max(1.0).round();
    let font = if theme.font_family.is_empty() {
        FALLBACK_FONT
    } else {
        theme.font_family.as_str()
    };
    let accent = model
        .accent
        .as_deref()
        .and_then(custom_hex)
        .unwrap_or_else(|| theme.accent.clone());
    let mut out = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\"");
    out.push_str(&format!(
        " width=\"{w:.0}\" height=\"{h:.0}\" viewBox=\"0 0 {w:.0} {h:.0}\" role=\"img\">"
    ));
    out.push_str(&format!(
        "<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>",
        escape(&theme.surface)
    ));
    out.push_str(&format!(
        "<rect x=\"0\" y=\"0\" width=\"3\" height=\"100%\" fill=\"{}\"/>",
        escape(&accent)
    ));
    out.push_str(&format!(
        "<rect x=\"0.5\" y=\"0.5\" width=\"{:.0}\" height=\"{:.0}\" fill=\"none\" stroke=\"{}\"/>",
        (w - 1.0).max(0.0),
        (h - 1.0).max(0.0),
        escape(&theme.border)
    ));
    out.push_str(&format!(
        "<text x=\"{PAD}\" y=\"{KIND_BASELINE}\" font-family=\"{}\" font-size=\"{KIND_SIZE}\" fill=\"{}\">{}</text>",
        escape(font),
        escape(&theme.text_muted),
        escape(&model.kind_label)
    ));
    out.push_str(&format!(
        "<text x=\"{PAD}\" y=\"{TITLE_BASELINE}\" font-family=\"{}\" font-size=\"{TITLE_SIZE}\" font-weight=\"600\" fill=\"{}\">{}</text>",
        escape(font),
        escape(&theme.text),
        escape(&model.title)
    ));
    for (index, line) in model.lines.iter().take(MAX_LINES).enumerate() {
        let y = LINES_BASELINE + LINE_GAP * index as f64;
        if y > h {
            break;
        }
        out.push_str(&format!(
            "<text x=\"{PAD}\" y=\"{y}\" font-family=\"{}\" font-size=\"{LINE_SIZE}\" fill=\"{}\">{}</text>",
            escape(font),
            escape(&theme.text_muted),
            escape(line)
        ));
    }
    out.push_str("</svg>");
    out
}

fn custom_hex(color: &str) -> Option<String> {
    let hex = color.strip_prefix('#')?;
    let digits = hex.chars().all(|c| c.is_ascii_hexdigit());
    (digits && (hex.len() == 3 || hex.len() == 6)).then(|| format!("#{}", hex.to_ascii_lowercase()))
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests;
