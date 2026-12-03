use serde_json::json;

use super::{
    cache_key, diff_patch, merge_inspector_payload, merge_patch, push_search_entry, search_entries, search_value,
};
use crate::types::{EXT_SEARCH_MAX_CHARS, EXT_SEARCH_MAX_ENTRIES};

#[test]
fn merge_patch_is_shallow_and_null_removes() {
    let base = json!({ "a": 1, "b": { "x": 1 }, "c": "keep" });
    let merged = merge_patch(&base, &json!({ "b": { "y": 2 }, "c": null }));
    assert_eq!(merged, json!({ "a": 1, "b": { "y": 2 } }));
}

#[test]
fn merge_patch_without_objects_replaces() {
    assert_eq!(merge_patch(&json!(1), &json!(2)), json!(2));
    assert_eq!(merge_patch(&json!({ "a": 1 }), &json!(null)), json!(null));
}

#[test]
fn diff_patch_skips_equal_and_reports_removals() {
    let base = json!({ "a": 1, "b": 2, "c": 3 });
    assert_eq!(diff_patch(&base, &base), None);
    assert_eq!(
        diff_patch(&base, &json!({ "a": 1, "b": 9 })),
        Some(json!({ "b": 9, "c": null }))
    );
    assert_eq!(diff_patch(&json!({ "a": 1 }), &json!({})), Some(json!({ "a": null })));
}

#[test]
fn search_entries_follow_manifest_order_and_the_4x200_budget() {
    let paths = vec![
        "payload.title".to_string(),
        "payload.missing".to_string(),
        "payload.nested.text".to_string(),
        "payload.blank".to_string(),
        "payload.title".to_string(),
        "payload.long".to_string(),
    ];
    let long = "长".repeat(EXT_SEARCH_MAX_CHARS + 20);
    let payload = json!({
        "title": "  Hello  ",
        "nested": { "text": "Hello" },
        "blank": "   ",
        "long": long,
    });
    let entries = search_entries(&payload, &paths);
    assert_eq!(
        entries,
        vec![
            "Hello".to_string(),
            long.chars().take(EXT_SEARCH_MAX_CHARS).collect::<String>(),
        ],
        "manifest order, trimmed, non-string/missing skipped, duplicate dropped"
    );

    let mut all = Vec::new();
    for index in 0..6 {
        push_search_entry(&mut all, &format!("entry-{index}"));
    }
    assert_eq!(all.len(), EXT_SEARCH_MAX_ENTRIES);
    assert_eq!(all[0], "entry-0");

    assert_eq!(search_value(&[]), serde_json::Value::Null);
    assert_eq!(search_value(&all), json!(all));
}

#[test]
fn cache_key_is_pinned_and_tracks_every_input() {
    let payload = json!({ "source": "a -> b", "themeID": 200 });
    // Pinned: the same bytes must hash identically on wasm and native (sha256 of the `|`-joined
    // inputs, first 32 hex chars).
    assert_eq!(
        cache_key("oink.d2", "0.1.0", &payload, 300.0, "dark", "snapshot"),
        "26475193a7b909c03ab48f34ec6f59bc"
    );
    let key = cache_key("oink.d2", "0.1.0", &payload, 300.0, "dark", "snapshot");
    assert_eq!(key, cache_key("oink.d2", "0.1.0", &payload, 300.4, "dark", "snapshot"));
    assert_ne!(
        key,
        cache_key("acme.memo", "0.1.0", &payload, 300.0, "dark", "snapshot")
    );
    assert_ne!(key, cache_key("oink.d2", "0.3.1", &payload, 300.0, "dark", "snapshot"));
    assert_ne!(
        key,
        cache_key(
            "oink.d2",
            "0.1.0",
            &json!({ "source": "a -> c" }),
            300.0,
            "dark",
            "snapshot"
        )
    );
    assert_ne!(key, cache_key("oink.d2", "0.1.0", &payload, 301.0, "dark", "snapshot"));
    assert_ne!(key, cache_key("oink.d2", "0.1.0", &payload, 300.0, "light", "snapshot"));
    assert_ne!(key, cache_key("oink.d2", "0.1.0", &payload, 300.0, "dark", "capture"));
    assert_eq!(key.len(), 32);
    assert!(key.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
}

#[test]
fn cache_key_ignores_object_key_order() {
    let first: serde_json::Value = serde_json::from_str(r#"{"a":1,"b":2}"#).unwrap();
    let second: serde_json::Value = serde_json::from_str(r#"{"b":2,"a":1}"#).unwrap();
    assert_eq!(
        cache_key("oink.d2", "0.1.0", &first, 300.0, "light", "snapshot"),
        cache_key("oink.d2", "0.1.0", &second, 300.0, "light", "snapshot")
    );
}

#[test]
fn inspector_merge_preserves_commits_made_while_the_panel_is_open() {
    let baseline = json!({ "query": "cat", "imageUrl": "https://img/a", "author": "A" });
    let latest = json!({ "query": "cat", "imageUrl": "https://img/b", "author": "B" });
    let local = json!({ "query": "dog", "imageUrl": "https://img/a", "author": "A" });
    let schema = json!({ "type": "object", "properties": {} });
    let merged = merge_inspector_payload(&latest, &local, &baseline, &schema).expect("changed");
    assert_eq!(merged["query"], "dog");
    assert_eq!(merged["imageUrl"], "https://img/b");
    assert_eq!(merged["author"], "B");
}

#[test]
fn inspector_merge_is_a_noop_without_edits() {
    let payload = json!({ "query": "cat" });
    let schema = json!({ "type": "object", "properties": {} });
    assert!(merge_inspector_payload(&payload, &payload, &payload, &schema).is_none());
}

#[test]
fn inspector_merge_fills_required_defaults() {
    let baseline = json!({ "query": "cat" });
    let latest = json!({ "query": "cat" });
    let schema = json!({
        "type": "object",
        "required": ["mode"],
        "properties": { "mode": { "type": "string", "default": "auto" } }
    });
    let merged = merge_inspector_payload(&latest, &baseline, &baseline, &schema).expect("default added");
    assert_eq!(merged["mode"], "auto");
}
