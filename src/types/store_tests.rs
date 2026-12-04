use serde_json::json;

use super::*;

#[test]
fn collection_round_trips_camel_case() {
    let value = json!({
        "id": "c1",
        "parentId": "home",
        "name": "Board",
        "kind": "collection",
        "data": { "color": "gray" },
        "sortOrder": 3,
        "deletedAt": null,
        "createdAt": 1,
        "updatedAt": 2
    });
    let collection: Collection = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(collection.parent_id.as_deref(), Some("home"));
    assert_eq!(collection.data["color"], "gray");
    assert_eq!(serde_json::to_value(&collection).unwrap(), value);
}

#[test]
fn missing_new_fields_have_defaults() {
    let item: Item = serde_json::from_value(json!({ "id": "i1" })).unwrap();
    assert_eq!(item.kind, "");
    assert_eq!(item.archived_at, None);
    assert!(item.data.is_null());

    let collection: Collection = serde_json::from_value(json!({ "id": "c1" })).unwrap();
    assert_eq!(collection.kind, COLLECTION_KIND);
}

#[test]
fn placement_keeps_subject_kind_opaque() {
    let placement: Placement = serde_json::from_value(json!({
        "id": "p1",
        "collectionId": "c1",
        "subjectKind": "item",
        "subjectId": "i1"
    }))
    .unwrap();
    assert_eq!(placement.subject_kind, SUBJECT_ITEM);
    assert_eq!(placement.x, 0.0);
    assert_eq!(placement.z, 0.0);
}

#[test]
fn store_event_renames_type() {
    let event: StoreEvent = serde_json::from_value(json!({
        "seq": 7,
        "id": "e1",
        "type": "item.created",
        "subjectKind": "item",
        "subjectId": "i1"
    }))
    .unwrap();
    assert_eq!(event.event_type, "item.created");
    assert_eq!(
        serde_json::to_value(&event).unwrap()["type"],
        "item.created"
    );
}
