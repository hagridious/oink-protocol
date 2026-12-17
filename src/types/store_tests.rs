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
    assert_eq!(serde_json::to_value(&event).unwrap()["type"], "item.created");
}

#[test]
fn update_patches_distinguish_explicit_null_from_missing() {
    let collection: UpdateCollection = serde_json::from_value(json!({ "name": "Board" })).unwrap();
    assert_eq!(collection.parent_id, None);
    assert_eq!(collection.w, None);

    let cleared: UpdateCollection = serde_json::from_value(json!({ "parentId": null, "w": null })).unwrap();
    assert_eq!(cleared.parent_id, Some(None));
    assert_eq!(cleared.w, Some(None));
    let wire = serde_json::to_value(&cleared).unwrap();
    assert!(wire["parentId"].is_null());
    assert!(wire["w"].is_null());

    let placement: UpdatePlacement = serde_json::from_value(json!({ "x": 1.0 })).unwrap();
    assert_eq!(placement.view_id, None);
    assert_eq!(placement.parent_id, None);
    assert_eq!(placement.w, None);
    assert_eq!(placement.h, None);

    let cleared: UpdatePlacement =
        serde_json::from_value(json!({ "viewId": null, "parentId": null, "w": null, "h": null })).unwrap();
    assert_eq!(cleared.view_id, Some(None));
    assert_eq!(cleared.parent_id, Some(None));
    assert_eq!(cleared.w, Some(None));
    assert_eq!(cleared.h, Some(None));
}

#[test]
fn tags_and_relations_round_trip_with_defaults() {
    let tag: Tag = serde_json::from_value(json!({
        "id": "t1",
        "name": "important",
        "color": "#f00",
        "createdAt": 1
    }))
    .unwrap();
    assert_eq!(tag.name, "important");
    assert_eq!(tag.color.as_deref(), Some("#f00"));
    assert_eq!(
        serde_json::to_value(&tag).unwrap(),
        json!({ "id": "t1", "name": "important", "color": "#f00", "createdAt": 1 })
    );

    let input: CreateTag = serde_json::from_value(json!({ "name": "important" })).unwrap();
    assert_eq!(input.color, None);
    assert!(serde_json::from_value::<CreateTag>(json!({ "color": "#f00" })).is_err());

    let relation: Relation = serde_json::from_value(json!({
        "id": "r1",
        "fromKind": "item",
        "fromId": "i1",
        "toKind": "collection",
        "toId": "c1",
        "kind": "filed-in",
        "createdAt": 2
    }))
    .unwrap();
    assert_eq!(relation.kind, "filed-in");
    assert!(relation.data.is_null());

    let input: CreateRelation = serde_json::from_value(json!({
        "fromKind": "item",
        "fromId": "i1",
        "toKind": "collection",
        "toId": "c1",
        "kind": "filed-in"
    }))
    .unwrap();
    assert!(input.data.is_null());
    assert!(
        serde_json::from_value::<CreateRelation>(json!({
            "fromKind": "item",
            "fromId": "i1",
            "toKind": "collection",
            "toId": "c1"
        }))
        .is_err()
    );
}

#[test]
fn store_response_envelopes_round_trip() {
    let collection = json!({ "id": "c1", "name": "Board" });
    let placement = json!({
        "id": "p1",
        "collectionId": "c1",
        "subjectKind": "collection",
        "subjectId": "c1"
    });
    let item = json!({ "id": "i1", "kind": "note", "title": "T" });

    let summary: StoreSummary = serde_json::from_value(json!({
        "collections": [collection.clone()],
        "placements": [placement.clone()],
        "itemCounts": { "c1": 3 }
    }))
    .unwrap();
    assert_eq!(summary.item_counts.get("c1"), Some(&3));
    assert_eq!(serde_json::to_value(&summary).unwrap()["itemCounts"]["c1"], 3);

    let snapshot: StoreSnapshot = serde_json::from_value(json!({
        "collection": collection.clone(),
        "placements": [placement.clone()],
        "items": [item.clone()]
    }))
    .unwrap();
    assert_eq!(snapshot.items[0].id, "i1");

    let patch: CollectionPatchResponse = serde_json::from_value(json!({
        "collection": collection.clone(),
        "placement": placement.clone(),
        "itemCount": 2
    }))
    .unwrap();
    assert_eq!(patch.placement.as_ref().unwrap().id, "p1");

    let trash: StoreTrash = serde_json::from_value(json!({
        "collections": [collection],
        "items": [item.clone()],
        "placements": [placement.clone()]
    }))
    .unwrap();
    assert_eq!(trash.collections.len(), 1);
    assert_eq!(trash.items.len(), 1);

    let restored: ItemRestoreResponse =
        serde_json::from_value(json!({ "item": item, "placements": [placement] })).unwrap();
    assert_eq!(restored.placements[0].subject_id, "c1");
}
