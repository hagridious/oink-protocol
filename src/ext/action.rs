//! Action execution model shared by the wasm runtime and the server bridge.
//!
//! `CardQueue` is the per-card serialization every controller call uses (one card queues,
//! different cards run concurrently); `trim_state` enforces the `state` declaration and the
//! 1 KiB budget; `ActionError` maps failures onto the stable `types::tool_error` codes.
//! No DOM, no store: native tests cover them.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};

use serde_json::{Map, Value};

use crate::types::tool_error as te;

/// Action timeout (decision S-02); callers never wait longer than this.
pub const TIMEOUT_MS: u32 = 2_000;
/// Hard cap the host never exceeds; the manifest cannot change either value.
pub const TIMEOUT_MAX_MS: u32 = 5_000;
/// Serialized `controller.state()` budget (`controller` contract in `oink-extensions/docs`).
pub const MAX_STATE_BYTES: usize = 1_024;

/// Why an action failed; each kind is one stable wire code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionErrorKind {
    /// The controller threw or the call could not be made.
    Failed,
    /// The controller did not answer inside [`TIMEOUT_MS`].
    Timeout,
    /// The action is not declared by the card type / the controller does not implement it.
    NotSupported,
}

impl ActionErrorKind {
    pub fn code(self) -> &'static str {
        match self {
            ActionErrorKind::Failed => te::ACTION_FAILED,
            ActionErrorKind::Timeout => te::ACTION_TIMEOUT,
            ActionErrorKind::NotSupported => te::NOT_SUPPORTED,
        }
    }
}

/// A failed action: a stable code plus a message safe to hand back to the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionError {
    pub kind: ActionErrorKind,
    pub message: String,
}

impl ActionError {
    pub fn failed(message: impl Into<String>) -> Self {
        Self {
            kind: ActionErrorKind::Failed,
            message: message.into(),
        }
    }

    pub fn timeout(action_id: &str) -> Self {
        Self {
            kind: ActionErrorKind::Timeout,
            message: format!("action `{action_id}` did not finish within {TIMEOUT_MS}ms"),
        }
    }

    pub fn not_supported(action_id: &str) -> Self {
        Self {
            kind: ActionErrorKind::NotSupported,
            message: format!("action `{action_id}` is not supported by this card"),
        }
    }

    pub fn code(&self) -> &'static str {
        self.kind.code()
    }
}

impl std::fmt::Display for ActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code(), self.message)
    }
}

/// A trimmed `state()` result; `truncated` asks the host to log the drop once.
#[derive(Clone, Debug, PartialEq)]
pub struct TrimmedState {
    pub value: Value,
    pub truncated: bool,
}

/// Keep only keys declared by the card type (BTreeMap key order).
///
/// Once the serialized object would exceed [`MAX_STATE_BYTES`] the remaining keys are dropped
/// (deterministically, same input → same output) and `truncated` is set.
pub fn trim_state(raw: &Value, declared: &BTreeMap<String, String>) -> TrimmedState {
    let empty = Value::Object(Map::new());
    let Some(raw) = raw.as_object() else {
        return TrimmedState {
            value: empty,
            truncated: false,
        };
    };
    let mut kept = Map::new();
    let mut truncated = false;
    for key in declared.keys() {
        let Some(value) = raw.get(key) else { continue };
        let mut candidate = kept.clone();
        candidate.insert(key.clone(), value.clone());
        let fits = serde_json::to_string(&Value::Object(candidate.clone()))
            .map(|text| text.len() <= MAX_STATE_BYTES)
            .unwrap_or(false);
        if fits {
            kept = candidate;
        } else {
            truncated = true;
            break;
        }
    }
    TrimmedState {
        value: Value::Object(kept),
        truncated,
    }
}

/// The new state when it differs from `before`; `None` means the action changed nothing.
pub fn changed_state(before: &Value, after: Value) -> Option<Value> {
    if before == &after { None } else { Some(after) }
}

/// Per-card mutex used by every controller call; cards never wait for each other.
#[derive(Default)]
pub struct CardQueue {
    busy: RefCell<HashSet<String>>,
}

impl CardQueue {
    /// `true` when this caller now owns the card (the previous owner must [`unlock`](Self::unlock)).
    pub fn try_lock(&self, card_id: &str) -> bool {
        self.busy.borrow_mut().insert(card_id.to_string())
    }

    pub fn unlock(&self, card_id: &str) {
        self.busy.borrow_mut().remove(card_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn declared(keys: &[&str]) -> BTreeMap<String, String> {
        keys.iter()
            .map(|key| ((*key).to_string(), "string".to_string()))
            .collect()
    }

    #[test]
    fn state_keeps_only_declared_keys() {
        let raw = json!({ "greeting": "hi", "count": 2, "secret": "no" });
        let trimmed = trim_state(&raw, &declared(&["count", "greeting"]));
        assert_eq!(trimmed.value, json!({ "count": 2, "greeting": "hi" }));
        assert!(!trimmed.truncated);
    }

    #[test]
    fn state_drops_keys_deterministically_over_the_budget() {
        let keys: Vec<String> = (0..40).map(|index| format!("k{index:02}")).collect();
        let mut raw = Map::new();
        for key in &keys {
            raw.insert(key.clone(), Value::String("x".repeat(80)));
        }
        let declared: BTreeMap<String, String> = keys.iter().map(|key| (key.clone(), "string".to_string())).collect();
        let raw = Value::Object(raw);
        let first = trim_state(&raw, &declared);
        let second = trim_state(&raw, &declared);
        assert!(first.truncated);
        assert_eq!(first, second, "same input, same output");
        let text = serde_json::to_string(&first.value).unwrap();
        assert!(text.len() <= MAX_STATE_BYTES, "{text}");
        let kept: Vec<&String> = first.value.as_object().unwrap().keys().collect();
        assert_eq!(kept, keys.iter().take(kept.len()).collect::<Vec<_>>());
    }

    #[test]
    fn state_without_declaration_is_empty() {
        let trimmed = trim_state(&json!({ "anything": true }), &BTreeMap::new());
        assert_eq!(trimmed.value, json!({}));
        assert!(!trimmed.truncated);
    }

    #[test]
    fn unchanged_state_is_not_returned() {
        assert_eq!(changed_state(&json!({ "a": 1 }), json!({ "a": 1 })), None);
        assert_eq!(
            changed_state(&json!({ "a": 1 }), json!({ "a": 2 })),
            Some(json!({ "a": 2 }))
        );
    }

    #[test]
    fn errors_map_to_the_stable_codes() {
        assert_eq!(ActionError::failed("boom").code(), te::ACTION_FAILED);
        assert_eq!(ActionError::timeout("greet").code(), te::ACTION_TIMEOUT);
        assert_eq!(ActionError::not_supported("greet").code(), te::NOT_SUPPORTED);
        assert!(ActionError::timeout("greet").message.contains("2000ms"));
        assert_eq!(ActionErrorKind::Failed.code(), "ACTION_FAILED");
    }

    #[test]
    fn queue_serializes_one_card_and_runs_cards_concurrently() {
        let queue = CardQueue::default();
        assert!(queue.try_lock("a"));
        assert!(!queue.try_lock("a"), "same card waits");
        assert!(queue.try_lock("b"), "a different card proceeds");
        queue.unlock("a");
        assert!(queue.try_lock("a"));
    }
}
