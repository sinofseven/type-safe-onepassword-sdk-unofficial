use serde_json::Value;
use type_safe_onepassword_sdk_unofficial::{Client, Error, ItemId, VaultId};

#[test]
fn wrapper_and_upstream_match_official_go_wire() {
    let fixtures: Vec<Value> = serde_json::from_str(include_str!("go.json")).unwrap();
    let vault = VaultId::new("fixture");
    let item = ItemId::new("fixture");

    for (index, case) in fixtures.iter().enumerate() {
        let method = case["method"].as_str().unwrap();
        let variant = case["case"].as_str().unwrap();
        let request = &case["request"];
        let mut client = Client::builder(format!("fixture-{index}")).build().unwrap();
        let result = match (method, variant) {
            ("ItemsCreate", _) => {
                let params = serde_json::from_value(request["params"].clone()).unwrap();
                client.items().create(&params).map(|_| ())
            }
            ("ItemsCreateAll", _) => {
                let params: Vec<_> = serde_json::from_value(request["params"].clone()).unwrap();
                let result = client.items().create_all(&vault, &params);
                if params.is_empty() {
                    assert_eq!(result.unwrap_err(), Error::InvalidArgument);
                    continue;
                }
                result.map(|_| ())
            }
            ("ItemsGet", _) => client
                .items()
                .get(&VaultId::new("fixture-vault"), &item)
                .map(|item| assert_eq!(item.vault_id.as_str(), "fixture-vault")),
            ("ItemsGetAll", _) => {
                let ids: Vec<_> = serde_json::from_value(request["item_ids"].clone()).unwrap();
                let result = client.items().get_all(&vault, &ids);
                if ids.is_empty() {
                    assert_eq!(result.unwrap_err(), Error::InvalidArgument);
                    continue;
                }
                result.map(|_| ())
            }
            ("ItemsDeleteAll", _) => {
                let ids: Vec<_> = serde_json::from_value(request["item_ids"].clone()).unwrap();
                let result = client.items().delete_all(&vault, &ids);
                if ids.is_empty() {
                    assert_eq!(result.unwrap_err(), Error::InvalidArgument);
                    continue;
                }
                result.map(|_| ())
            }
            ("ItemsPut", _) => {
                let item = serde_json::from_value(request["item"].clone()).unwrap();
                client.items().put(&item).map(|_| ())
            }
            ("ItemsList", "minimal") => client.items().list(&vault).map(|_| ()),
            ("VaultsList", "minimal") => client.vaults().list().map(|_| ()),
            // The corresponding options and VaultsGet are absent from the public wrapper.
            ("ItemsList" | "VaultsList", "empty") | ("VaultsGet", "full") => continue,
            _ => panic!("unclassified fixture: {method}/{variant}"),
        };
        assert!(result.is_ok(), "{method}/{variant}: {result:?}");
    }
}
