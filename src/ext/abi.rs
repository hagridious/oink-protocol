//! Pure payload helpers shared by the extension runtime and its services.
//!
//! `merge_patch` is the `svc.commit` write rule (RFC 7386 at the payload root); `diff_patch`
//! turns two payloads into the `controller.update(patch)` argument; `cache_key` identifies a
//! poster by extension, version, canonical payload, render width, theme mode and level.
//! No DOM, no store: native tests cover them.

use std::collections::HashSet;

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::types::{EXT_SEARCH_MAX_CHARS, EXT_SEARCH_MAX_ENTRIES};

/// Shallow merge into the payload root; `null` removes the key.
pub fn merge_patch(base: &Value, patch: &Value) -> Value {
    let (Some(base), Some(patch)) = (base.as_object(), patch.as_object()) else {
        return patch.clone();
    };
    let mut out: Map<String, Value> = base.clone();
    for (key, value) in patch {
        if value.is_null() {
            out.remove(key);
        } else {
            out.insert(key.clone(), value.clone());
        }
    }
    Value::Object(out)
}

/// Inspector save: copy only values that differ from the panel's baseline into the
/// latest stored payload, so commits made while the panel was open survive.
///
/// Returns `None` when nothing changed (a no-op save). Required fields that carry a
/// schema default are filled when missing; otherwise the server-side schema check
/// would reject an otherwise untouched save.
pub fn merge_inspector_payload(latest: &Value, local: &Value, baseline: &Value, schema: &Value) -> Option<Value> {
    let mut merged = latest.clone();
    let mut changed = false;
    if let (Some(local), Some(baseline), Some(merged)) =
        (local.as_object(), baseline.as_object(), merged.as_object_mut())
    {
        for (key, value) in local {
            if baseline.get(key) != Some(value) {
                merged.insert(key.clone(), value.clone());
                changed = true;
            }
        }
    }
    if merge_required_defaults(&mut merged, schema) {
        changed = true;
    }
    changed.then_some(merged)
}

fn merge_required_defaults(payload: &mut Value, schema: &Value) -> bool {
    let Some(properties) = schema.get("properties").and_then(Value::as_object) else {
        return false;
    };
    let required: HashSet<&str> = schema
        .get("required")
        .and_then(Value::as_array)
        .map(|required| required.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let Some(object) = payload.as_object_mut() else {
        return false;
    };
    let mut changed = false;
    for key in required {
        if !object.contains_key(key)
            && let Some(default) = properties.get(key).and_then(|node| node.get("default"))
        {
            object.insert(key.to_string(), default.clone());
            changed = true;
        }
    }
    changed
}

/// Top-level diff for `controller.update(patch)`: `None` when nothing changed.
pub fn diff_patch(previous: &Value, next: &Value) -> Option<Value> {
    if previous == next {
        return None;
    }
    let (Some(previous), Some(next)) = (previous.as_object(), next.as_object()) else {
        return Some(next.clone());
    };
    let mut patch = Map::new();
    for (key, value) in next {
        if previous.get(key) != Some(value) {
            patch.insert(key.clone(), value.clone());
        }
    }
    for key in previous.keys() {
        if !next.contains_key(key) {
            patch.insert(key.clone(), Value::Null);
        }
    }
    (!patch.is_empty()).then_some(Value::Object(patch))
}

/// The `data.search` index derived from `cardTypes[].search` paths, in manifest order.
///
/// Only string values count; entries are trimmed, truncated to
/// [`EXT_SEARCH_MAX_CHARS`], de-duplicated and capped at [`EXT_SEARCH_MAX_ENTRIES`].
pub fn search_entries(payload: &Value, paths: &[String]) -> Vec<String> {
    let mut entries = Vec::new();
    for path in paths {
        if let Some(text) = payload_path(payload, path).and_then(Value::as_str) {
            push_search_entry(&mut entries, text);
        }
    }
    entries
}

/// Add one trimmed, truncated, de-duplicated entry while there is room.
pub fn push_search_entry(entries: &mut Vec<String>, text: &str) {
    if entries.len() >= EXT_SEARCH_MAX_ENTRIES {
        return;
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return;
    }
    let text: String = trimmed.chars().take(EXT_SEARCH_MAX_CHARS).collect();
    if !entries.contains(&text) {
        entries.push(text);
    }
}

/// `data.search` value: the array, or `null` to clear the field when nothing is indexed.
pub fn search_value(entries: &[String]) -> Value {
    if entries.is_empty() {
        Value::Null
    } else {
        Value::Array(entries.iter().cloned().map(Value::String).collect())
    }
}

pub fn payload_path<'a>(payload: &'a Value, path: &str) -> Option<&'a Value> {
    let mut node = payload;
    for part in path.strip_prefix("payload.")?.split('.') {
        node = node.get(part)?;
    }
    Some(node)
}

/// Poster key: first 32 lowercase hex chars of
/// `sha256(extensionId | version | canonical(payload) | width | mode | level)`.
///
/// `serde_json` here has `preserve_order` enabled (a server dependency asks for it), so
/// `to_string` keeps insertion order; [`canonical_json`] sorts object keys itself. Both
/// targets therefore hash the same bytes for the same value.
pub fn cache_key(extension_id: &str, version: &str, payload: &Value, width: f64, mode: &str, level: &str) -> String {
    let canonical_payload = canonical_json(payload);
    let input = format!("{extension_id}|{version}|{canonical_payload}|{width:.0}|{mode}|{level}");
    let digest = Sha256::digest(input.as_bytes());
    use std::fmt::Write as _;
    let mut out = String::with_capacity(32);
    for byte in digest.iter().take(16) {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Compact JSON with object keys sorted (arrays keep their order); the canonical payload.
fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut out = String::from("{");
            for (index, key) in keys.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).unwrap_or_default());
                out.push(':');
                if let Some(child) = map.get(*key) {
                    out.push_str(&canonical_json(child));
                }
            }
            out.push('}');
            out
        }
        Value::Array(items) => {
            let mut out = String::from("[");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&canonical_json(item));
            }
            out.push(']');
            out
        }
        scalar => serde_json::to_string(scalar).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests;
