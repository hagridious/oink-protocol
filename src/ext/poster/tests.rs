//! `svg` / 主题 / poster 字节判别的单测（`model(&Card, …)` 的测试在画布仓 `oink-canvas/ui/src/ext/poster/tests.rs`）。

use super::*;
use serde_json::json;

fn model() -> PosterModel {
    PosterModel {
        title: "Flow".to_string(),
        kind_label: "D2 diagram".to_string(),
        lines: vec!["start: A".to_string()],
        accent: None,
    }
}

fn theme() -> PosterTheme {
    PosterTheme {
        mode: "light".to_string(),
        surface: "#ffffff".to_string(),
        text: "#1f2937".to_string(),
        text_muted: "#6b7280".to_string(),
        border: "#e5e7eb".to_string(),
        accent: "#f97316".to_string(),
        font_family: "system-ui".to_string(),
    }
}

#[test]
fn svg_is_byte_identical_for_identical_inputs() {
    let first = svg(&model(), &theme(), 300.0, 340.0);
    let second = svg(&model(), &theme(), 300.0, 340.0);
    assert_eq!(first, second);
    assert!(first.starts_with("<svg "));
}

#[test]
fn markup_never_reaches_the_output_unescaped() {
    let hostile = "<script>alert('x')</script> & \"quoted\"";
    let m = PosterModel {
        title: hostile.to_string(),
        kind_label: hostile.to_string(),
        lines: vec![hostile.to_string()],
        accent: None,
    };
    let svg = svg(&m, &theme(), 300.0, 340.0);
    assert!(!svg.contains("<script>"));
    assert!(svg.contains("&lt;script&gt;"));
    assert!(svg.contains("&amp;"));
    assert!(svg.contains("&quot;"));
    assert!(svg.contains("&apos;"));
}

#[test]
fn custom_card_colour_is_used_but_only_as_hex() {
    let mut custom = model();
    custom.accent = Some("#FF8800".to_string());
    assert!(svg(&custom, &theme(), 300.0, 340.0).contains("fill=\"#ff8800\""));

    let mut hostile = model();
    hostile.accent = Some("\"/><script>".to_string());
    let svg = svg(&hostile, &theme(), 300.0, 340.0);
    assert!(!svg.contains("<script>"));
    assert!(svg.contains("fill=\"#f97316\""));
}

#[test]
fn theme_bundle_needs_every_colour() {
    let bundle = json!({
        "mode": "dark",
        "surface": "#111111",
        "text": "#eeeeee",
        "textMuted": "#999999",
        "border": "#333333",
        "accent": "#f97316"
    });
    let theme = PosterTheme::from_bundle(&bundle).expect("complete bundle");
    assert_eq!(theme.mode, "dark");
    assert!(theme.font_family.is_empty());

    let mut broken = bundle;
    broken["border"] = json!("");
    assert!(PosterTheme::from_bundle(&broken).is_none());
}

#[test]
fn poster_bytes_are_classified_by_magic() {
    assert_eq!(mime_of(b"\x89PNG\r\n\x1a\nrest"), Some(PNG_MIME));
    assert_eq!(mime_of(b"  \n<svg></svg>"), Some(SVG_MIME));
    assert_eq!(mime_of(b"<svg><script>alert(1)</script></svg>"), None);
    assert_eq!(mime_of(b"<html></html>"), None);
    assert_eq!(PosterLevel::from_bytes(b"<svg/>"), PosterLevel::Snapshot);
    assert_eq!(PosterLevel::from_bytes(b"\x89PNG\r\n\x1a\n"), PosterLevel::Capture);
}
