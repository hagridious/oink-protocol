use super::*;

#[test]
fn api_error_envelope_round_trips_and_defaults_missing_fields() {
    let envelope = ApiErrorEnvelope {
        error: ApiErrorBody {
            code: api_error::NOT_FOUND.to_string(),
            message: "missing".to_string(),
        },
    };
    let wire = serde_json::to_value(&envelope).unwrap();
    assert_eq!(
        wire,
        serde_json::json!({ "error": { "code": "NOT_FOUND", "message": "missing" } })
    );
    assert_eq!(serde_json::from_value::<ApiErrorEnvelope>(wire).unwrap(), envelope);

    let partial: ApiErrorEnvelope = serde_json::from_str(r#"{"error":{"code":"IN_USE"}}"#).unwrap();
    assert_eq!(partial.error.code, api_error::IN_USE);
    assert!(partial.error.message.is_empty());
}

#[test]
fn generic_and_domain_codes_share_one_value() {
    assert_eq!(share_error::NOT_FOUND, api_error::NOT_FOUND);
    assert_eq!(share_error::INTERNAL, api_error::INTERNAL);
    assert_eq!(ops_error::TOO_MANY_OPS, "TOO_MANY_OPS");
    assert_eq!(api_error::PRECONDITION_FAILED, "PRECONDITION_FAILED");
    assert_eq!(api_error::BAD_REQUEST, "BAD_REQUEST");
}

#[test]
fn domain_error_codes_keep_their_wire_strings() {
    assert_eq!(chat_error::NOT_CONFIGURED, "NOT_CONFIGURED");
    assert_eq!(chat_error::AGENT_DISABLED, "AGENT_DISABLED");
    assert_eq!(chat_error::ALL.len(), 10);
    assert_eq!(contact_error::ARCHIVED, "CONTACT_ARCHIVED");
    assert_eq!(contact_error::NOT_PERSON, "CONTACT_NOT_PERSON");
    assert_eq!(brand_error::SOURCE_UNAVAILABLE, "BRAND_SOURCE_UNAVAILABLE");
    assert_eq!(discover_error::NO_CACHE, "DISCOVER_NO_CACHE");
    assert_eq!(link_error::NO_META, "NO_META");
}
