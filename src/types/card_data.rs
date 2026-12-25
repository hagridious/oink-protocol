//! 每种 kind 的 `data` 认哪些键（契约 = `oink-core/docs/contract/data/storage.md` 的 kind·data 表）。
//! 只挡键名不挡值的类型：值的形状校验各自有更近的判据（`oink-core/src/server/capabilities/tools/` 的
//! `mcp_tools/common.rs` 与 `schema.rs`）。`source` / `runId` / `discoverId` 是落库时补的来源键，不当模型输入拒绝。

use serde_json::Value;

use super::CardKind;

/// 这个 kind 的 `data` 认哪些键；create / update / batch / PATCH 不做键名校验。
pub fn allowed_keys(kind: CardKind) -> &'static [&'static str] {
    use CardKind as K;
    match kind {
        K::Note => &["text", "content", "title", "noteHeight"],
        K::Image => &["assetId", "description", "hideDescription"],
        K::Link => &[
            "version",
            "view",
            "media",
            "url",
            "title",
            "description",
            "faviconUrl",
            "coverUrl",
            "hideDescription",
            "hideCover",
            "fetchError",
        ],
        K::File => &["assetId", "fileName", "ext"],
        // Table 写入走独立的 `create_table` / `write_table`；这里认的是库里 data 的形状。
        K::Table => &["version", "columns", "rows", "title", "showTitle", "collapsed", "chart"],
        // Draw 的笔迹是几何数据，创建入口不收；画完保存走 update/`/ops`。
        K::Draw => &["w", "h", "strokes"],
        // 扩展卡的 `data` 是信封；payload 内部由扩展自己的 schema 决定，这里不列。
        K::Ext(_) => &["format", "payload", "meta"],
    }
}

/// 更新用的判据：只挡「这次引入/改动的、这个 kind 不认识的键」，由 `/ops` 的 update 经 canvas domain 调用。
/// `null` 放行（RFC 7386 删键）；与当前值完全相同的键放行（老数据里的历史坏键不该让整张卡存不进去）。
pub fn unknown_key_vs_current(kind: CardKind, patch: &Value, current: &Value) -> Option<String> {
    if matches!(kind, CardKind::Ext(_)) {
        return None;
    }
    let allowed = allowed_keys(kind);
    let current_obj = current.as_object();
    for (key, value) in patch.as_object()? {
        if allowed.contains(&key.as_str())
            || matches!(key.as_str(), "source" | "runId" | "discoverId" | "locked")
            || value.is_null()
            || current_obj.is_some_and(|o| o.get(key) == Some(value))
        {
            continue;
        }
        let expected = if allowed.is_empty() {
            "this kind takes no data".to_string()
        } else {
            allowed.join(", ")
        };
        return Some(format!(
            "`{}` has no data key `{key}` (expected: {expected})",
            kind.as_str()
        ));
    }
    None
}

/// 把卡片的 `data` 当对象可变借用：不是对象就先换成空对象（`data` 契约恒为对象）。
/// `oink-canvas/ui/src/store/note.rs` 的 `save_note_content` 与 `oink-canvas/ui/src/store/card.rs` 的 `save_card_fields` 共用。
pub fn ensure_object(data: &mut serde_json::Value) -> &mut serde_json::Map<String, serde_json::Value> {
    if !data.is_object() {
        *data = serde_json::Value::Object(serde_json::Map::new());
    }
    data.as_object_mut().expect("ensure_object 刚把 data 归一成对象")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn each_kind_rejects_another_kinds_key() {
        let current = json!({});
        assert!(unknown_key_vs_current(CardKind::Note, &json!({ "url": "https://example.com" }), &current).is_some());
        assert!(unknown_key_vs_current(CardKind::Image, &json!({ "text": "x" }), &current).is_some());
        assert!(unknown_key_vs_current(CardKind::Table, &json!({ "text": "x" }), &current).is_some());
    }

    #[test]
    fn known_and_stamped_keys_pass() {
        let current = json!({});
        assert_eq!(
            unknown_key_vs_current(
                CardKind::Note,
                &json!({ "text": "x", "content": {}, "noteHeight": 646.0 }),
                &current
            ),
            None
        );
        // note 的 title 是可选元数据；showTitle/collapsed 不是这个 kind 的键。
        assert_eq!(
            unknown_key_vs_current(CardKind::Note, &json!({ "title": "t" }), &current),
            None
        );
        assert!(unknown_key_vs_current(CardKind::Note, &json!({ "showTitle": true }), &current).is_some());
        assert!(unknown_key_vs_current(CardKind::Note, &json!({ "collapsed": true }), &current).is_some());
        assert_eq!(
            unknown_key_vs_current(
                CardKind::Image,
                &json!({ "assetId": "a", "source": "agent", "runId": "r" }),
                &current
            ),
            None
        );
        assert_eq!(
            unknown_key_vs_current(CardKind::Note, &json!({ "text": "x" }), &current),
            None
        );
        // null 放行；与当前值相同的旧键放行；改成新值才拒。
        assert_eq!(
            unknown_key_vs_current(CardKind::Note, &json!({ "legacy": null }), &json!({"legacy": 1})),
            None
        );
        assert_eq!(
            unknown_key_vs_current(CardKind::Note, &json!({ "legacy": 1 }), &json!({"legacy": 1})),
            None
        );
        assert!(unknown_key_vs_current(CardKind::Note, &json!({ "legacy": 2 }), &json!({"legacy": 1})).is_some());
    }

    #[test]
    fn note_title_and_height_are_known_keys() {
        let data = json!({ "text": "hello", "title": "Greeting", "noteHeight": 420 });
        assert_eq!(unknown_key_vs_current(CardKind::Note, &data, &json!({})), None);
    }

    #[test]
    fn extension_data_is_opaque_to_the_key_table() {
        let kind = CardKind::from_name("ext:acme.memo:memo").expect("ext kind");
        assert_eq!(
            unknown_key_vs_current(kind, &json!({ "anything": 1 }), &json!({})),
            None
        );
    }
}
