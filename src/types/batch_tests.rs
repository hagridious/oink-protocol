use serde_json::json;

use super::*;

#[test]
fn update_patches_round_trip_camel_case() {
    let value = json!({
        "ops": [
            {
                "op": "update_item",
                "value": { "id": "i1", "patch": { "title": "T", "data": { "text": "Body" }, "archived": true } }
            },
            {
                "op": "update_placement",
                "value": { "id": "p1", "patch": { "x": 12.5, "parentId": null, "w": 260.0, "data": { "color": null } } }
            },
            {
                "op": "update_collection",
                "value": { "id": "c1", "patch": { "name": "N", "parentId": null, "data": { "icon": "text:A" } } }
            }
        ]
    });
    let batch: StoreBatch = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(batch.ops.len(), 3);
    assert_eq!(serde_json::to_value(&batch).unwrap(), value);

    let BatchOp::UpdatePlacement { patch, .. } = &batch.ops[1] else {
        panic!("expected update_placement");
    };
    assert_eq!(patch.parent_id, Some(None), "explicit null clears parent");
    assert_eq!(patch.w, Some(Some(260.0)));
}

#[test]
fn delete_ops_round_trip() {
    let value = json!({
        "ops": [
            { "op": "delete_item", "value": { "id": "i1" } },
            { "op": "delete_placement", "value": { "id": "p1" } },
            { "op": "delete_collection", "value": { "id": "c1" } }
        ]
    });
    let batch: StoreBatch = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(&batch).unwrap(), value);
}

#[test]
fn create_ops_use_the_generic_store_inputs() {
    let value = json!({
        "ops": [
            {
                "op": "create_item",
                "value": { "id": "i1", "kind": "note", "title": "T", "data": { "text": "B" }, "searchText": "B" }
            },
            {
                "op": "create_placement",
                "value": { "id": "p1", "collectionId": "c1", "subjectKind": "item", "subjectId": "i1", "x": 10, "y": 20 }
            },
            {
                "op": "create_collection",
                "value": { "id": "c1", "parentId": "root", "name": "N", "kind": "collection", "data": {} }
            }
        ]
    });
    let batch: StoreBatch = serde_json::from_value(value).unwrap();
    assert!(matches!(batch.ops[0], BatchOp::CreateItem(_)));
    assert!(matches!(batch.ops[1], BatchOp::CreatePlacement(_)));
    assert!(matches!(batch.ops[2], BatchOp::CreateCollection(_)));
}

#[test]
fn missing_patch_fields_mean_unchanged() {
    let item: ItemPatch = serde_json::from_value(json!({})).unwrap();
    let placement: PlacementPatch = serde_json::from_value(json!({})).unwrap();
    let collection: CollectionPatch = serde_json::from_value(json!({})).unwrap();
    assert!(item.is_empty());
    assert!(placement.is_empty());
    assert!(collection.is_empty());
    assert_eq!(placement.parent_id, None, "missing parentId is not explicit null");
}

#[test]
fn result_wire_is_camel_case_with_sorted_revs() {
    let result = BatchResult {
        created_items: vec!["i1".into()],
        changed_items: vec!["i1".into()],
        created_placements: vec![],
        changed_placements: vec![],
        created_collections: vec!["c2".into()],
        changed_collections: vec!["c2".into()],
        touched_collections: vec!["c1".into(), "c2".into()],
        revs: [("c2".to_string(), 1), ("c1".to_string(), 2)].into_iter().collect(),
    };
    let value = serde_json::to_value(&result).unwrap();
    assert_eq!(value["createdItems"], json!(["i1"]));
    assert_eq!(value["createdCollections"], json!(["c2"]));
    assert_eq!(value["touchedCollections"], json!(["c1", "c2"]));
    assert_eq!(value["revs"], json!({ "c1": 2, "c2": 1 }));
}

#[test]
fn upsert_and_purge_ops_round_trip() {
    let value = json!({
        "ops": [
            {
                "op": "upsert_item",
                "value": { "id": "i1", "kind": "note", "data": {} }
            },
            {
                "op": "upsert_placement",
                "value": { "id": "p1", "collectionId": "c1", "subjectKind": "item", "subjectId": "i1" }
            },
            { "op": "purge_item", "value": { "id": "i1" } },
            { "op": "purge_collection", "value": { "id": "c1" } }
        ]
    });
    let batch: StoreBatch = serde_json::from_value(value.clone()).unwrap();
    assert!(matches!(batch.ops[0], BatchOp::UpsertItem(_)));
    assert!(matches!(batch.ops[1], BatchOp::UpsertPlacement(_)));
    assert!(matches!(batch.ops[2], BatchOp::PurgeItem { .. }));
    assert!(matches!(batch.ops[3], BatchOp::PurgeCollection { .. }));
}

#[test]
fn unknown_op_is_rejected() {
    let error = serde_json::from_value::<StoreBatch>(json!({ "ops": [{ "op": "upsert_card", "value": {} }] }))
        .expect_err("unknown op must not deserialize");
    assert!(error.to_string().contains("unknown variant"), "{error}");
}
