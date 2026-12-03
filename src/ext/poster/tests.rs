use super::*;
use crate::ext::model::Ui;
use serde_json::json;

const KIND: &str = "ext:oink.d2:diagram";

fn card(kind: &str, payload: Value) -> Card {
    Card {
        id: "c1".to_string(),
        board_id: "b1".to_string(),
        kind: crate::types::CardKind::from_name(kind).expect("ext kind"),
        x: 0.0,
        y: 0.0,
        w: Some(300.0),
        h: Some(340.0),
        color: None,
        z_index: 0,
        data: json!({ "payload": payload }),
        deleted_at: None,
        created_at: 0,
        updated_at: 0,
    }
}

fn diagram_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "source": { "type": "string" },
            "sketch": { "type": "boolean" },
            "themeID": { "type": "integer" }
        }
    })
}

fn diagram_ui() -> Ui {
    serde_json::from_value(json!({ "order": ["title", "source", "sketch", "themeID"] })).expect("ui")
}

fn source<'a>(schema: &'a Value, ui: &'a Ui, title_path: Option<&'a str>) -> PosterSource<'a> {
    PosterSource {
        type_name: "D2 diagram",
        title_path,
        schema: Some(schema),
        ui: Some(ui),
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
fn skips_the_title_field_and_booleans() {
    let schema = diagram_schema();
    let ui = diagram_ui();
    let card = card(
        KIND,
        json!({ "title": "Flow", "source": "start: A\nA -> B", "sketch": true, "themeID": 0 }),
    );
    let poster = model(&card, Some(source(&schema, &ui, Some("payload.title"))));
    assert_eq!(poster.title, "Flow");
    assert_eq!(poster.kind_label, "D2 diagram");
    // title is already the heading; booleans read as noise without their key.
    assert_eq!(poster.lines, vec!["start: A\nA -> B".to_string(), "0".to_string()]);
}

#[test]
fn hidden_fields_are_not_in_the_auto_poster() {
    let schema = json!({
        "type": "object",
        "properties": {
            "query": { "type": "string" },
            "imageUrl": { "type": "string" },
            "author": { "type": "string" }
        }
    });
    let ui: Ui = serde_json::from_value(json!({
        "order": ["query", "imageUrl", "author"],
        "hidden": ["imageUrl"]
    }))
    .expect("ui");
    let card = card(
        KIND,
        json!({
            "query": "cat",
            "imageUrl": "https://images.example.com/photo?ixid=keep",
            "author": "Jane"
        }),
    );
    let poster = model(&card, Some(source(&schema, &ui, Some("payload.query"))));
    assert_eq!(poster.title, "cat");
    assert!(
        !poster.lines.iter().any(|line| line.contains("images.example.com")),
        "hidden URL leaked into poster lines: {:?}",
        poster.lines
    );
    assert!(poster.lines.iter().any(|line| line == "Jane"));
}

#[test]
fn falls_back_to_schema_order_without_ui_order() {
    let schema = json!({
        "type": "object",
        "properties": {
            "alpha": { "type": "string" },
            "beta": { "type": "string" }
        }
    });
    let ui: Ui = serde_json::from_value(json!({})).expect("ui");
    let card = card(KIND, json!({ "beta": "B", "alpha": "A" }));
    let poster = model(&card, Some(source(&schema, &ui, None)));
    assert_eq!(poster.lines, vec!["A".to_string(), "B".to_string()]);
}

#[test]
fn empty_payload_keeps_the_type_name_and_no_lines() {
    let schema = diagram_schema();
    let ui = diagram_ui();
    let poster = model(
        &card(KIND, json!({})),
        Some(source(&schema, &ui, Some("payload.title"))),
    );
    assert_eq!(poster.title, "D2 diagram");
    assert!(poster.lines.is_empty());
    let svg = svg(&poster, &theme(), 300.0, 340.0);
    assert!(svg.starts_with("<svg "));
    assert!(svg.contains("D2 diagram"));
}

#[test]
fn missing_fields_and_unknown_order_keys_do_not_panic() {
    let schema = json!({ "type": "object" });
    let ui: Ui = serde_json::from_value(json!({ "order": ["nope"] })).expect("ui");
    let poster = model(
        &card(KIND, json!({})),
        Some(source(&schema, &ui, Some("payload.title"))),
    );
    assert_eq!(poster.title, "D2 diagram");
    assert!(poster.lines.is_empty());
    assert!(!svg(&poster, &theme(), 300.0, 340.0).is_empty());
}

#[test]
fn missing_schema_yields_no_lines() {
    let card = card(KIND, json!({ "title": "Flow" }));
    let poster = model(
        &card,
        Some(PosterSource {
            type_name: "D2 diagram",
            title_path: Some("payload.title"),
            schema: None,
            ui: None,
        }),
    );
    assert_eq!(poster.title, "Flow");
    assert!(poster.lines.is_empty());
}

#[test]
fn uninstalled_extension_falls_back_to_the_card_type_id() {
    let poster = model(&card(KIND, json!({ "title": "Flow", "sketch": true })), None);
    assert_eq!(poster.title, "diagram");
    assert_eq!(poster.kind_label, "diagram");
    // No schema: scalar payload values are shown anyway, so the card stays readable.
    assert_eq!(poster.lines, vec!["Flow".to_string()]);
}

#[test]
fn long_values_are_truncated() {
    let schema = diagram_schema();
    let ui = diagram_ui();
    let card = card(KIND, json!({ "title": "Flow", "source": "x".repeat(200) }));
    let poster = model(&card, Some(source(&schema, &ui, Some("payload.title"))));
    let line = &poster.lines[0];
    assert_eq!(line.chars().count(), MAX_LINE_CHARS + 1);
    assert!(line.ends_with('…'));
}

#[test]
fn long_titles_are_truncated() {
    let schema = diagram_schema();
    let ui = diagram_ui();
    let card = card(KIND, json!({ "title": "y".repeat(100) }));
    let poster = model(&card, Some(source(&schema, &ui, Some("payload.title"))));
    assert_eq!(poster.title.chars().count(), MAX_TITLE_CHARS + 1);
    assert!(poster.title.ends_with('…'));
}

#[test]
fn svg_is_byte_identical_for_identical_inputs() {
    let schema = diagram_schema();
    let ui = diagram_ui();
    let card = card(KIND, json!({ "title": "Flow", "source": "a -> b" }));
    let first = svg(
        &model(&card, Some(source(&schema, &ui, Some("payload.title")))),
        &theme(),
        300.0,
        340.0,
    );
    let second = svg(
        &model(&card, Some(source(&schema, &ui, Some("payload.title")))),
        &theme(),
        300.0,
        340.0,
    );
    assert_eq!(first, second);
}

#[test]
fn markup_never_reaches_the_output_unescaped() {
    let schema = diagram_schema();
    let ui = diagram_ui();
    let hostile = "<script>alert('x')</script> & \"quoted\"";
    let card = card(KIND, json!({ "title": hostile, "source": hostile }));
    let svg = svg(
        &model(&card, Some(source(&schema, &ui, Some("payload.title")))),
        &theme(),
        300.0,
        340.0,
    );
    assert!(!svg.contains("<script>"));
    assert!(svg.contains("&lt;script&gt;"));
    assert!(svg.contains("&amp;"));
    assert!(svg.contains("&quot;"));
    assert!(svg.contains("&apos;"));
}

#[test]
fn custom_card_colour_is_used_but_only_as_hex() {
    let schema = diagram_schema();
    let ui = diagram_ui();
    let mut custom = card(KIND, json!({}));
    custom.color = Some("#FF8800".to_string());
    let poster = model(&custom, Some(source(&schema, &ui, None)));
    assert!(svg(&poster, &theme(), 300.0, 340.0).contains("fill=\"#ff8800\""));

    let mut hostile = card(KIND, json!({}));
    hostile.color = Some("\"/><script>".to_string());
    let poster = model(&hostile, Some(source(&schema, &ui, None)));
    let svg = svg(&poster, &theme(), 300.0, 340.0);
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
