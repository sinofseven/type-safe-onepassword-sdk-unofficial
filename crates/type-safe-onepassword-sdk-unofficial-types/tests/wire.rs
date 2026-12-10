#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::{Value, json};
use type_safe_onepassword_sdk_unofficial_types::*;

#[derive(Deserialize)]
struct Case {
    method: String,
    case: String,
    request: Value,
    response: Value,
}

fn cases(json: &str) -> Vec<Case> {
    serde_json::from_str(json).expect("parse synthetic SDK captures")
}

fn normalize_js_create(value: &mut Value) {
    let params = value.as_object_mut().expect("create params object");
    for field in ["fields", "sections", "tags", "websites", "files"] {
        if params
            .get(field)
            .and_then(Value::as_array)
            .is_some_and(Vec::is_empty)
        {
            params.remove(field);
        }
    }
    if let Some(doc) = params.get_mut("document") {
        normalize_js_attachment(doc);
    }
    if let Some(files) = params.get_mut("files") {
        files
            .as_array_mut()
            .expect("files array")
            .iter_mut()
            .for_each(normalize_js_attachment);
    }
}

fn normalize_js_attachment(attachment: &mut Value) {
    let bytes: Vec<u8> = serde_json::from_value(attachment["content"].take()).unwrap();
    attachment["content"] = json!(STANDARD.encode(bytes));
}

#[test]
fn sdk_captures_agree_after_known_request_differences() {
    fn by_case(capture: &str) -> BTreeMap<(String, String), (Value, Value)> {
        let mut indexed = BTreeMap::new();
        for case in cases(capture) {
            assert!(
                indexed
                    .insert((case.method, case.case), (case.request, case.response))
                    .is_none(),
                "duplicate fixture case"
            );
        }
        indexed
    }

    let go = by_case(include_str!("fixtures/go.json"));
    let mut js = by_case(include_str!("fixtures/js.json"));
    assert!(!go.is_empty());
    assert_eq!(go.keys().collect::<Vec<_>>(), js.keys().collect::<Vec<_>>());
    for ((method, variant), (expected_request, expected_response)) in go {
        let (mut request, response) = js.remove(&(method.clone(), variant.clone())).unwrap();
        match method.as_str() {
            "ItemsCreate" => normalize_js_create(&mut request["params"]),
            "ItemsCreateAll" => request["params"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .for_each(normalize_js_create),
            "VaultsList" if request == json!({}) => request = json!({"params": null}),
            _ => {}
        }
        assert_eq!(request, expected_request, "{method}/{variant} request");
        assert_eq!(response, expected_response, "{method}/{variant} response");
    }
}

#[test]
fn create_and_put_requests_match_sdk_captures() {
    for (is_js, fixture) in [
        (false, include_str!("fixtures/go.json")),
        (true, include_str!("fixtures/js.json")),
    ] {
        for case in cases(fixture) {
            match case.method.as_str() {
                "ItemsCreate" | "ItemsCreateAll" => {
                    let params = &case.request["params"];
                    let encoded = if case.method == "ItemsCreateAll" {
                        let model: Vec<ItemCreateParams> =
                            serde_json::from_value(params.clone()).unwrap();
                        serde_json::to_value(model).unwrap()
                    } else {
                        let model: ItemCreateParams =
                            serde_json::from_value(params.clone()).unwrap();
                        serde_json::to_value(model).unwrap()
                    };
                    let mut expected = params.clone();
                    if is_js {
                        if let Some(batch) = expected.as_array_mut() {
                            batch.iter_mut().for_each(normalize_js_create);
                        } else {
                            normalize_js_create(&mut expected);
                        }
                    }
                    assert_eq!(encoded, expected, "{} {}", case.method, case.case);
                }
                "ItemsPut" => {
                    let item: Item = serde_json::from_value(case.request["item"].clone()).unwrap();
                    assert_eq!(serde_json::to_value(item).unwrap(), case.request["item"]);
                }
                _ => {}
            }
        }
    }
}

#[test]
fn sdk_response_captures_decode() {
    for fixture in [
        include_str!("fixtures/go.json"),
        include_str!("fixtures/js.json"),
    ] {
        for case in cases(fixture) {
            match case.method.as_str() {
                "ItemsCreate" | "ItemsGet" | "ItemsPut" => {
                    let item: Item = serde_json::from_value(case.response).unwrap();
                    assert_eq!(item.id.as_str(), "fixture");
                }
                "ItemsGetAll" => {
                    let batch: ItemsGetAllResponse = serde_json::from_value(case.response).unwrap();
                    if case.case == "minimal" {
                        assert_eq!(
                            batch.individual_responses[0].error,
                            Some(ItemsGetAllError::Internal)
                        );
                    }
                }
                "ItemsCreateAll" => {
                    let batch: ItemsUpdateAllResponse =
                        serde_json::from_value(case.response).unwrap();
                    if case.case == "minimal" {
                        assert_eq!(
                            batch.individual_responses[0].error,
                            Some(ItemUpdateFailureReason::Internal)
                        );
                    }
                }
                "ItemsDeleteAll" => {
                    let batch: ItemsDeleteAllResponse =
                        serde_json::from_value(case.response).unwrap();
                    if case.case == "minimal" {
                        assert_eq!(
                            batch.individual_responses[&ItemId::new("fixture")].error,
                            Some(ItemUpdateFailureReason::Internal)
                        );
                    }
                }
                "ItemsList" => {
                    let _: Vec<ItemOverview> = serde_json::from_value(case.response).unwrap();
                }
                "VaultsList" => {
                    let _: Vec<VaultOverview> = serde_json::from_value(case.response).unwrap();
                }
                "VaultsGet" => {
                    let vault: Vault = serde_json::from_value(case.response).unwrap();
                    assert_eq!(vault.id.as_str(), "fixture");
                }
                _ => panic!("unexpected fixture method"),
            }
        }
    }
}

#[test]
fn optional_union_and_integer_boundaries() {
    for input in [
        json!({"type": "SshKey"}),
        json!({"type": "SshKey", "content": null}),
    ] {
        let details: ItemFieldDetails = serde_json::from_value(input).unwrap();
        assert!(matches!(
            details,
            ItemFieldDetails::SshKey { content: None }
        ));
        assert_eq!(
            serde_json::to_value(details).unwrap(),
            json!({"type": "SshKey"})
        );
    }
    let otp: ItemFieldDetails =
        serde_json::from_value(json!({"type": "Otp", "content": {"code":"synthetic-canary"}}))
            .unwrap();
    assert!(!format!("{otp:?}").contains("synthetic-canary"));
    assert!(
        serde_json::from_value::<ItemFieldDetails>(json!({"type": "Future", "content": {}}))
            .is_err()
    );
    let entry: BatchEntry<Item, ItemsGetAllError> = serde_json::from_value(
        json!({"content":null, "error":{"type":"future","message":"synthetic-canary"}}),
    )
    .unwrap();
    assert!(entry.content.is_none());
    assert_eq!(entry.error, Some(ItemsGetAllError::Unknown));
    assert!(!format!("{entry:?}").contains("synthetic-canary"));
    for size in [0, u64::from(u32::MAX), u64::from(u32::MAX) + 1] {
        let file = serde_json::from_value::<FileAttributes>(
            json!({"id":"file","name":"example","size":size}),
        );
        assert_eq!(file.is_ok(), u32::try_from(size).is_ok());
    }
}

#[test]
fn binary_encodings_and_bounds() {
    for (wire, expected) in [
        (json!([0, 1, 65, 255]), "AAFB/w=="),
        (json!([]), ""),
        (json!("AAFB/w=="), "AAFB/w=="),
        (json!(""), ""),
    ] {
        let bytes: SecretBytes = serde_json::from_value(wire).unwrap();
        assert_eq!(serde_json::to_value(bytes).unwrap(), json!(expected));
    }
    for wire in [json!([256]), json!([-1]), json!("?"), Value::Null] {
        assert!(serde_json::from_value::<SecretBytes>(wire).is_err());
    }
}

#[test]
fn references_are_validated_even_on_deserialization() {
    let input = "op://Private/日本語/password?attribute=otp";
    let reference = SecretReference::new(input).unwrap();
    assert_eq!(serde_json::to_value(&reference).unwrap(), json!(input));
    assert_eq!(
        serde_json::from_value::<SecretReference>(json!(input)).unwrap(),
        reference
    );
    assert!(!format!("{reference:?}").contains("Private"));
    for invalid in [
        "https://vault/item/field",
        "op://vault/item",
        "op://vault//field",
        "op://vault/item/field\n",
    ] {
        assert!(serde_json::from_value::<SecretReference>(json!(invalid)).is_err());
    }
}

#[test]
fn required_item_collections_and_unknown_properties() {
    let mut item = cases(include_str!("fixtures/go.json"))
        .into_iter()
        .find(|case| case.method == "ItemsGet" && case.case == "empty")
        .unwrap()
        .response;
    let complete: Item = serde_json::from_value(item.clone()).unwrap();
    assert!(complete.fields.is_empty());
    item["fields"] = Value::Null;
    assert!(serde_json::from_value::<Item>(item.clone()).is_err());
    item["fields"] = json!([]);
    item["futureProperty"] = json!("synthetic-canary");
    assert!(serde_json::from_value::<Item>(item).is_err());
}

#[test]
fn batch_preserves_successes_and_failures() {
    let item = cases(include_str!("fixtures/go.json"))
        .into_iter()
        .find(|case| case.method == "ItemsGet" && case.case == "full")
        .unwrap()
        .response;
    let response: ItemsGetAllResponse = serde_json::from_value(json!({
        "individualResponses": [
            {"content":item, "error":null},
            {"error":{"type":"itemNotFound"}}
        ]
    }))
    .unwrap();
    let [first, second] = response.individual_responses.as_slice() else {
        panic!("expected both batch results");
    };
    assert!(first.content.is_some() && first.error.is_none());
    assert!(second.content.is_none());
    assert_eq!(second.error, Some(ItemsGetAllError::ItemNotFound));
}
