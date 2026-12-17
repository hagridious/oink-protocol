//! **每种 kind 的 `data` 认哪些键**（契约 = `docs/contract/data/storage.md` 的 kind·data 表）。
//!
//! 这张表只回答"这个 kind 的 `data` 长什么样"，不是"模型该写哪几个键"：创建、更新、
//! 以及容器/分享的宽严判断都从这一份取。`create_items` 用它把"猜键名"变成不可能；
//! 更新（`update_item` / `PATCH /api/items/{id}` / `/ops` 的 update）在**合并层**用它挡住
//! "写一个没人读的键"：`data` 合并会把键原样落库，而前端只认表里的键，写错了不会报错、
//! 只会静默少画一块。
//!
//! **只挡键名，不挡值的类型**：值的形状校验（URL 只收 https、组成员 id 必须存在、表格结构）
//! 各自有更近的判据，见 `oink-core/src/server/capabilities/tools/` 的 `mcp_tools/common.rs` 与 `schema.rs`。
//! `source` / `runId` 是落库时由 `oink-canvas/domain/src/lib.rs` 的 `stamp` 补的框架键，`discoverId` 是「发现」拖入时
//! 客户端补的来源键：都不算模型输入，也不该因为一次更新被拒。

use serde_json::Value;

use super::CardKind;

/// 这个 kind 的 `data` 认哪些键。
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
        // Table 的结构写入走独立的 `create_table` / `write_table`，但写核心仍会看到整份
        // `table` 载荷（`version` 与 `extras` 一起落库）；这里认的是"库里 data 的形状"，
        // 不是"模型能通过 create_items 传什么"。
        K::Table => &["version", "columns", "rows", "title", "showTitle", "collapsed", "chart"],
        // Draw 的笔迹是几何数据，创建入口不收；但画笔画完保存时走的是 update/`/ops`。
        K::Draw => &["w", "h", "strokes"],
        // 扩展卡的 `data` 是信封；payload 内部由扩展自己的 schema 决定（M2），这里不列。
        K::Ext(_) => &["format", "payload", "meta"],
    }
}

/// `data` 里有没有这个 kind 不认识的键（忽略框架/客户端盖的 `source` / `runId` / `discoverId`
/// 与所有卡通用的 `locked`）。
///
/// `discoverId` 是「发现」拖入时客户端补的来源记录键（所有 kind 都可能带），不是模型输入。
/// 返回给人/模型看的句子；`None` = 全部认识。调用方按自己的错误通道包一层。
pub fn unknown_key(kind: CardKind, data: &Value) -> Option<String> {
    // 扩展卡的 payload 对宿主不透明；信封形状由 `types::ext_data_is_valid` 校验。
    if matches!(kind, CardKind::Ext(_)) {
        return None;
    }
    bad_key(kind, data, false)
}

/// **更新**用的判据：只挡"这次引入/改动的、这个 kind 不认识的键"。
///
/// - `null` 放行（RFC 7386 的删键，删掉历史遗留键是修复而不是破坏）；
/// - 与当前值**完全相同**的键放行：老数据里可能已经有历史坏键（例如用 `{text}` 建的 table），
///   一次改名不该因此整张卡都存不进去；只有真的写入一个新值才拒。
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

fn bad_key(kind: CardKind, data: &Value, allow_null: bool) -> Option<String> {
    let allowed = allowed_keys(kind);
    let obj = data.as_object()?;
    let bad = obj
        .iter()
        .find(|(k, v)| {
            !allowed.contains(&k.as_str())
                && !matches!(k.as_str(), "source" | "runId" | "discoverId" | "locked")
                && !(allow_null && v.is_null())
        })
        .map(|(k, _)| k)?;
    let expected = if allowed.is_empty() {
        "this kind takes no data".to_string()
    } else {
        allowed.join(", ")
    };
    Some(format!(
        "`{}` has no data key `{bad}` (expected: {expected})",
        kind.as_str()
    ))
}

/// 把卡片的 `data` 当**对象**可变借用：不是对象就先换成空对象（`data` 契约恒为对象）。
///
/// `oink-canvas/ui/src/store/note.rs` 的 `save_note_content` 与 `oink-canvas/ui/src/store/card.rs` 的 `save_card_fields` 共用这一份，别在别处再写 `is_object()` 兜底 + `unwrap()`；这里的 `expect` 紧跟刚做的归一，逻辑上不可达。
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
        assert!(unknown_key(CardKind::Note, &json!({ "url": "https://example.com" })).is_some());
        assert!(unknown_key(CardKind::Image, &json!({ "text": "x" })).is_some());
        assert!(unknown_key(CardKind::Table, &json!({ "text": "x" })).is_some());
    }

    #[test]
    fn known_and_stamped_keys_pass() {
        assert_eq!(unknown_key(CardKind::Note, &json!({ "text": "x" })), None);
        assert_eq!(
            unknown_key(
                CardKind::Note,
                &json!({ "text": "x", "content": {}, "noteHeight": 646.0 })
            ),
            None
        );
        // note 的 title 是可选元数据；showTitle/collapsed 仍不是这个 kind 的键。
        assert_eq!(unknown_key(CardKind::Note, &json!({ "title": "t" })), None);
        assert!(unknown_key(CardKind::Note, &json!({ "showTitle": true })).is_some());
        assert!(unknown_key(CardKind::Note, &json!({ "collapsed": true })).is_some());
        assert_eq!(
            unknown_key(
                CardKind::Image,
                &json!({ "assetId": "a", "source": "agent", "runId": "r" })
            ),
            None
        );
    }

    #[test]
    fn note_title_and_height_are_known_keys() {
        let data = json!({ "text": "hello", "title": "Greeting", "noteHeight": 420 });
        assert_eq!(unknown_key(CardKind::Note, &data), None);
    }

    #[test]
    fn extension_data_is_opaque_to_the_key_table() {
        let kind = CardKind::from_name("ext:acme.memo:memo").expect("ext kind");
        assert_eq!(unknown_key(kind, &json!({ "format": 1, "payload": { "x": 1 } })), None);
        assert_eq!(unknown_key(kind, &json!({ "anything": true })), None);
        assert_eq!(
            unknown_key_vs_current(kind, &json!({ "anything": 1 }), &json!({})),
            None
        );
    }
}
