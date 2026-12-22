//! `data_keys`（跨机器内容层白名单）的单测：只认 kind、不需要画布 `Card`。
//!
//! 「URL 直出」判据（`plain_url_of`）的测试在画布仓 `oink-canvas/ui/src/card_exchange/tests.rs`。

use super::*;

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
    assert!(data_keys(CardKind::Draw).is_empty(), "笔迹字节不进容器");
    assert_eq!(
        data_keys(CardKind::from_name("ext:acme.memo:memo").expect("ext kind")),
        ["format", "payload", "meta", "search"],
        "扩展卡搬信封内容与索引；runId 等宿主临时键不跨机器"
    );
}

/// `todo` 不在任何 kind 的线上名字里，容器也不再搬 `items`。
#[test]
fn retired_todo_kind_is_gone() {
    assert_eq!(CardKind::from_name("todo"), None);
    assert!(!data_keys(CardKind::Note).contains(&"items"));
}
