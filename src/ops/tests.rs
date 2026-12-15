//! `ops` 的共享算术单测（完整 diff/rebase 的测试在画布仓 `oink-canvas/ui/src/ops/tests.rs`）。
//!
//! 这几个常量/哈希是**服务端与客户端共用的同一份实现**，值变了就是 wire 行为变化（网格/分段），
//! 所以这里把取值与 FNV-1a 的已知向量钉住。

use super::*;
use crate::types::GroupMemberKind;

#[test]
fn shared_constants_are_the_wire_values() {
    assert_eq!(MAX_OPS, 100, "服务端按这个数拒绝超限批次，客户端按它切段");
    assert_eq!(GRID, 10.0, "拖拽/粘贴/agent 落点共用同一网格");
    assert_eq!(COPY_OFFSET, GRID * 2.0, "副本偏移 = 两个网格");
}

#[test]
fn fnv1a64_matches_known_vectors() {
    // FNV-1a 64 的公开已知向量（offset basis 与 prime 都没动过）。
    assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
}

#[test]
fn card_patch_keeps_the_wire_spelling_and_omits_missing_fields() {
    let patch = CardPatch {
        h: Some(Some(148.0)),
        board_id: Some("b2".into()),
        ..Default::default()
    };
    assert!(!patch.is_empty());
    let op = Op::Update {
        card_id: "c1".into(),
        patch,
    };
    assert_eq!(
        serde_json::to_value(&op).unwrap(),
        serde_json::json!({
            "op": "update",
            "cardId": "c1",
            "patch": { "h": 148.0, "boardId": "b2" }
        })
    );
}

#[test]
fn double_option_distinguishes_missing_null_and_value() {
    let missing: CardPatch = serde_json::from_value(serde_json::json!({})).unwrap();
    assert_eq!(missing.h, None);
    let null: CardPatch = serde_json::from_value(serde_json::json!({ "h": null })).unwrap();
    assert_eq!(null.h, Some(None));
    let value: CardPatch = serde_json::from_value(serde_json::json!({ "h": 12.5 })).unwrap();
    assert_eq!(value.h, Some(Some(12.5)));
}

#[test]
fn group_member_and_group_create_round_trip() {
    let op = Op::GroupCreate {
        group_id: Some("g1".into()),
        x: 1.0,
        y: 2.0,
        w: Some(300.0),
        z: Some(3.0),
        title: Some("Group".into()),
        color: None,
        collapsed: None,
        show_title: None,
        locked: None,
        members: vec![GroupMember {
            kind: GroupMemberKind::Board,
            id: "b1".into(),
            col: 1,
        }],
    };
    let value = serde_json::to_value(&op).unwrap();
    assert_eq!(
        value["members"][0],
        serde_json::json!({ "kind": "board", "id": "b1", "col": 1 })
    );
    let parsed: Op = serde_json::from_value(value).unwrap();
    assert_eq!(parsed, op);
}
