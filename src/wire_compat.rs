//! Wire compatibility samples: older payloads keep documented defaults; current public wire shapes stay pinned.

use serde_json::json;

use crate::state::ServerEndpoint;
use crate::types::extensions::{ExtErrorBody, ExtErrorEnvelope, ExtFetchResponse};
use crate::types::share::{ImportBoardMeta, ShareWarning};
use crate::types::store::{
    Collection, CollectionPatchResponse, Item, ItemRestoreResponse, Placement, StoreEvent, StoreSnapshot, StoreSummary,
    StoreTrash,
};
use crate::types::view::{MemberRecord, ViewBoardRecord, ViewCardRecord, ViewGroupRecord};
use crate::types::{
    ActionRequest, AgentSettings, BoardAgentConfig, ChatEntry, ChatEvent, ChatToolNote, Event, SessionList, VersionInfo,
};

#[test]
fn older_event_payloads_fill_new_default_fields() {
    let event: Event = serde_json::from_value(json!({
        "boardId": "b1",
        "rev": "r1",
        "origin": "user",
        "changedCardIds": ["c1"]
    }))
    .expect("legacy cards-changed event");
    assert_eq!(event.changed_group_ids, Vec::<String>::new());
    assert_eq!(event.client_id, "");
    assert_eq!(event.seq, 0, "seq is SSE-only and never required in JSON");

    let action: ActionRequest =
        serde_json::from_value(json!({"id": "a1", "cardId": "c1", "action": "open"})).expect("legacy action");
    assert_eq!(action.params, serde_json::Value::Null);
}

#[test]
fn older_store_events_and_index_fields_keep_defaults() {
    let event: StoreEvent = serde_json::from_value(json!({
        "seq": 7,
        "id": "e1",
        "type": "item.created",
        "subjectKind": "item",
        "subjectId": "c1"
    }))
    .expect("legacy store event");
    assert_eq!(event.actor, "");
    assert_eq!(event.data, serde_json::Value::Null);
    assert_eq!(event.created_at, 0);

    let board: ViewBoardRecord = serde_json::from_value(json!({
        "id": "b1",
        "name": "Board",
        "sortOrder": 0,
        "createdAt": 1,
        "updatedAt": 1
    }))
    .expect("legacy view board");
    assert!(!board.locked && !board.pinned && board.show_dot_grid);

    let card: ViewCardRecord = serde_json::from_value(json!({
        "id": "c1",
        "boardId": "b1",
        "kind": "note",
        "x": 1.0,
        "y": 2.0,
        "zIndex": 0,
        "data": {},
        "createdAt": 1,
        "updatedAt": 1
    }))
    .expect("legacy view card");
    assert!(card.w.is_none() && card.color.is_none());

    let group: ViewGroupRecord = serde_json::from_value(json!({
        "id": "g1",
        "boardId": "b1",
        "title": "Group",
        "x": 0.0,
        "y": 0.0,
        "w": 100.0,
        "z": 0.0,
        "color": null,
        "collapsed": false,
        "showTitle": true,
        "locked": false,
        "createdAt": 1,
        "updatedAt": 1
    }))
    .expect("legacy view group");
    assert!(group.members.is_empty());

    let member: MemberRecord = serde_json::from_value(json!({"kind": "card", "id": "c1"})).expect("legacy member");
    assert_eq!((member.id.as_str(), member.col), ("c1", 0));
    assert!(serde_json::from_value::<MemberRecord>(json!({"kind": "nope", "id": "c1"})).is_err());
}

#[test]
fn extension_and_share_envelopes_keep_optional_fields() {
    let fetch: ExtFetchResponse = serde_json::from_value(json!({
        "status": 200,
        "ok": true,
        "contentType": "application/json",
        "body": "{}"
    }))
    .expect("ext fetch response");
    assert_eq!(fetch.content_type, "application/json");

    let err: ExtErrorEnvelope = serde_json::from_value(json!({
        "error": {"code": "UNKNOWN_EXTENSION", "message": "missing"}
    }))
    .expect("ext error without permissions");
    assert_eq!(err.error.permissions, None);
    let err_with = ExtErrorEnvelope {
        error: ExtErrorBody {
            code: "PERMISSIONS_CHANGED".into(),
            message: "changed".into(),
            permissions: Some(vec!["network".into()]),
        },
    };
    assert_eq!(
        serde_json::to_value(&err_with).unwrap()["error"]["permissions"][0],
        "network"
    );

    let meta: ImportBoardMeta =
        serde_json::from_value(json!({"name": "Board", "showDotGrid": false})).expect("legacy import board meta");
    assert!(!meta.show_dot_grid);
    assert_eq!(meta.grid(), crate::types::CanvasGrid::Off);

    let warning: ShareWarning =
        serde_json::from_value(json!({"code": "TEXT_TOO_LARGE"})).expect("legacy share warning");
    assert!(warning.card_id.is_none() && warning.detail.is_none());
}

#[test]
fn endpoint_and_version_timestamps_stay_epoch_seconds() {
    let endpoint: ServerEndpoint = serde_json::from_value(json!({
        "port": 8078,
        "pid": 1,
        "startedAt": 1_700_000_000,
        "version": "0.1.0",
        "dataDir": "/tmp/oink",
        "tokenPath": "/tmp/oink/token"
    }))
    .expect("server endpoint");
    assert_eq!(endpoint.started_at, 1_700_000_000);
    let version: VersionInfo = serde_json::from_value(json!({
        "version": "0.1.0",
        "schemaVersion": 27,
        "startedAt": 1_700_000_000,
        "dataDir": "/tmp/oink"
    }))
    .expect("version info");
    assert_eq!(version.started_at, 1_700_000_000);
}

#[test]
fn older_agent_settings_keep_new_defaults_and_legacy_follow_view_value() {
    let settings: AgentSettings = serde_json::from_value(json!({
        "enabled": true,
        "read": true,
        "write": false,
        "delete": false,
        "maxCards": 10,
        "followView": false
    }))
    .expect("旧 agent.json 缺新字段仍可解析");
    assert!(settings.enabled);
    assert!(!settings.write && !settings.delete);
    assert_eq!(settings.max_cards, 10);
    assert!(!settings.mcp_read_only, "新字段缺键 = 默认只读关");
    assert!(settings.act, "新字段缺键 = 动作工具默认开");
    assert!(settings.sensitive_ok.is_empty());
    assert!(settings.capabilities.is_empty());
    assert!(!settings.follow_view, "旧 false 保留可解析；服务端读侧再归一为 true");
}

#[test]
fn older_chat_payloads_fill_new_defaults() {
    let entry: ChatEntry =
        serde_json::from_value(json!({ "role": "user", "text": "hi" })).expect("旧聊天记录可缺新增字段");
    assert_eq!(entry.seq, 0);
    assert!(entry.tools.is_empty());
    assert!(!entry.running);
    assert_eq!(entry.ts, 0);

    let note: ChatToolNote =
        serde_json::from_value(json!({ "action": "read", "isError": false })).expect("旧工具记录可缺 detail");
    assert_eq!(note.detail, "");

    let list: SessionList = serde_json::from_value(json!({ "sessions": [] })).expect("旧会话列表可缺 activeSessionId");
    assert_eq!(list.active_session_id, None);

    let agent: BoardAgentConfig =
        serde_json::from_value(json!({ "boardId": "b1" })).expect("旧板级 agent 配置可缺新增字段");
    assert_eq!(agent.persona, Default::default());
    assert!(agent.active_session_id.is_none());
    assert_eq!(agent.updated_at, 0);

    let finished: ChatEvent = serde_json::from_value(json!({
        "kind": "finished",
        "boardId": "b1",
        "sessionId": "s1",
        "reason": "stop"
    }))
    .expect("旧 finished 事件可缺 usage");
    assert!(matches!(finished, ChatEvent::Finished { usage: None, .. }));
}

#[test]
fn older_store_response_envelopes_fill_new_defaults() {
    let summary: StoreSummary =
        serde_json::from_value(json!({ "collections": [], "placements": [] })).expect("legacy store summary");
    assert!(summary.item_counts.is_empty());

    let patch: CollectionPatchResponse =
        serde_json::from_value(json!({ "collection": { "id": "c1" } })).expect("legacy collection patch response");
    assert!(patch.placement.is_none());
    assert_eq!(patch.item_count, 0);
    assert_eq!(patch.collection.kind, crate::types::store::COLLECTION_KIND);

    let trash: StoreTrash = serde_json::from_value(json!({})).expect("legacy store trash");
    assert!(trash.collections.is_empty() && trash.items.is_empty() && trash.placements.is_empty());

    let restored: ItemRestoreResponse =
        serde_json::from_value(json!({ "item": { "id": "i1" } })).expect("legacy item restore response");
    assert_eq!(restored.item.id, "i1");
    assert!(restored.placements.is_empty());
}

#[test]
fn current_store_snapshot_shape_is_pinned() {
    let snapshot = StoreSnapshot {
        collection: Collection {
            id: "b1".into(),
            parent_id: None,
            name: "Home".into(),
            kind: "collection".into(),
            data: json!({ "canvasBg": null }),
            sort_order: 0,
            deleted_at: None,
            created_at: 1,
            updated_at: 2,
        },
        placements: vec![Placement {
            id: "p1".into(),
            collection_id: "b1".into(),
            view_id: Some("v1".into()),
            parent_id: None,
            subject_kind: "item".into(),
            subject_id: "c1".into(),
            x: 1.0,
            y: 2.0,
            w: Some(300.0),
            h: Some(200.0),
            z: 0.0,
            sort_order: 0,
            data: json!({ "locked": true }),
            deleted_at: None,
            created_at: 1,
            updated_at: 2,
        }],
        items: vec![Item {
            id: "c1".into(),
            kind: "ext:acme.memo:note".into(),
            title: "Memo".into(),
            data: json!({ "format": 1, "payload": { "text": "hi" } }),
            archived_at: None,
            deleted_at: None,
            created_at: 1,
            updated_at: 2,
        }],
    };
    assert_eq!(
        serde_json::to_value(&snapshot).unwrap(),
        json!({
            "collection": {
                "id": "b1", "parentId": null, "name": "Home", "kind": "collection",
                "data": { "canvasBg": null }, "sortOrder": 0, "deletedAt": null,
                "createdAt": 1, "updatedAt": 2
            },
            "placements": [{
                "id": "p1", "collectionId": "b1", "viewId": "v1", "parentId": null,
                "subjectKind": "item", "subjectId": "c1", "x": 1.0, "y": 2.0,
                "w": 300.0, "h": 200.0, "z": 0.0, "sortOrder": 0,
                "data": { "locked": true }, "deletedAt": null, "createdAt": 1, "updatedAt": 2
            }],
            "items": [{
                "id": "c1", "kind": "ext:acme.memo:note", "title": "Memo",
                "data": { "format": 1, "payload": { "text": "hi" } },
                "archivedAt": null, "deletedAt": null, "createdAt": 1, "updatedAt": 2
            }]
        })
    );
}

#[test]
fn current_view_record_shapes_are_pinned() {
    use crate::types::GroupMemberKind;

    let board = ViewBoardRecord {
        id: "b1".into(),
        name: "Home".into(),
        parent_id: None,
        x: Some(0.0),
        y: Some(0.0),
        w: Some(160.0),
        deleted_at: None,
        sort_order: 0,
        created_at: 1,
        updated_at: 2,
        color: None,
        locked: false,
        pinned: false,
        pinned_at: None,
        dock_order: None,
        z: 0.0,
        icon: None,
        canvas_bg: None,
        show_dot_grid: true,
        grid_style: None,
        canvas_zoom: None,
        canvas_pan_x: None,
        canvas_pan_y: None,
        card_count: Some(1),
    };
    assert_eq!(
        serde_json::to_value(&board).unwrap(),
        json!({
            "id": "b1", "name": "Home", "parentId": null, "x": 0.0, "y": 0.0, "w": 160.0,
            "deletedAt": null, "sortOrder": 0, "createdAt": 1, "updatedAt": 2, "color": null,
            "locked": false, "pinned": false, "pinnedAt": null, "dockOrder": null, "z": 0.0,
            "icon": null, "canvasBg": null, "showDotGrid": true, "gridStyle": null,
            "canvasZoom": null, "canvasPanX": null, "canvasPanY": null, "cardCount": 1
        })
    );

    let card = ViewCardRecord {
        id: "c1".into(),
        board_id: "b1".into(),
        kind: crate::types::CardKind::from_db("ext:acme.memo:note"),
        x: 10.0,
        y: 20.0,
        w: Some(300.0),
        h: None,
        color: None,
        z_index: 0,
        data: json!({ "format": 1, "payload": { "text": "hi" } }),
        deleted_at: None,
        created_at: 1,
        updated_at: 2,
    };
    assert_eq!(
        serde_json::to_value(&card).unwrap(),
        json!({
            "id": "c1", "boardId": "b1", "kind": "ext:acme.memo:note", "x": 10.0, "y": 20.0,
            "w": 300.0, "h": null, "color": null, "zIndex": 0,
            "data": { "format": 1, "payload": { "text": "hi" } },
            "deletedAt": null, "createdAt": 1, "updatedAt": 2
        })
    );

    let group = ViewGroupRecord {
        id: "g1".into(),
        board_id: "b1".into(),
        title: "Group".into(),
        x: 0.0,
        y: 0.0,
        w: Some(320.0),
        h: None,
        z: 0.0,
        color: None,
        collapsed: false,
        show_title: true,
        locked: false,
        deleted_at: None,
        created_at: 1,
        updated_at: 2,
        members: vec![MemberRecord {
            kind: GroupMemberKind::Card,
            id: "c1".into(),
            col: 0,
        }],
    };
    assert_eq!(
        serde_json::to_value(&group).unwrap(),
        json!({
            "id": "g1", "boardId": "b1", "title": "Group", "x": 0.0, "y": 0.0, "w": 320.0, "h": null,
            "z": 0.0, "color": null, "collapsed": false, "showTitle": true, "locked": false,
            "deletedAt": null, "createdAt": 1, "updatedAt": 2,
            "members": [{ "kind": "card", "id": "c1", "col": 0 }]
        })
    );
}
