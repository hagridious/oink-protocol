use super::*;
use crate::types::Card;

fn card(kind: CardKind, data: serde_json::Value) -> Card {
    Card {
        id: "c1".into(),
        board_id: "b1".into(),
        kind,
        x: 0.0,
        y: 0.0,
        w: None,
        h: None,
        color: None,
        z_index: 0,
        data,
        deleted_at: None,
        created_at: 1,
        updated_at: 2,
    }
}

#[test]
fn content_keys_cover_the_container_kinds() {
    assert_eq!(
        data_keys(CardKind::Note),
        ["text", "content", "title", "noteHeight"],
        "note 的内容层必须覆盖正文、canonical、标题与用户高度"
    );
    assert!(data_keys(CardKind::Link).contains(&"url"), "link 必须搬运 url");
    assert!(data_keys(CardKind::Image).is_empty(), "图片字节不进容器");
    assert!(data_keys(CardKind::File).is_empty(), "文件字节不进容器");
}

/// todo 已退役：线上名字不再被任何 kind 认领，容器也不会再搬 `items`。
#[test]
fn retired_todo_kind_is_gone() {
    assert_eq!(CardKind::from_name("todo"), None);
    assert!(!data_keys(CardKind::Note).contains(&"items"));
}

#[test]
fn only_url_cards_copy_their_url() {
    let link = card(CardKind::Link, serde_json::json!({ "url": "https://example.com" }));
    assert_eq!(plain_url_of(&link), Some("https://example.com"));
    let empty = card(CardKind::Link, serde_json::json!({ "url": "  " }));
    assert_eq!(plain_url_of(&empty), None, "半成品卡没有可复制的 URL");
    assert_eq!(
        plain_url_of(&card(CardKind::Note, serde_json::json!({ "text": "x" }))),
        None,
        "只有 link 走 URL 直出"
    );
}
