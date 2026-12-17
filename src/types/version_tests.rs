use super::*;

#[test]
fn version_info_round_trips_and_defaults_missing_fields() {
    let info = VersionInfo {
        version: "0.1.0".into(),
        schema_version: 27,
        started_at: 1797485911,
        data_dir: "/tmp/oink".into(),
    };
    let wire = serde_json::to_value(&info).unwrap();
    assert_eq!(
        wire,
        serde_json::json!({
            "version": "0.1.0",
            "schemaVersion": 27,
            "startedAt": 1797485911,
            "dataDir": "/tmp/oink"
        })
    );
    assert_eq!(serde_json::from_value::<VersionInfo>(wire).unwrap(), info);

    let old: VersionInfo = serde_json::from_str(r#"{"version":"0.0.9"}"#).unwrap();
    assert_eq!(old.version, "0.0.9");
    assert!(old.data_dir.is_empty());
}
