#![forbid(unsafe_code)]
#![cfg(target_os = "macos")]

use type_safe_onepassword_sdk_unofficial::{Client, Error, ItemId, SecretReference, VaultId};

fn required(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name} for the Desktop App test"))
}

#[test]
#[ignore = "requires a Desktop App account, a disposable fixture, and interactive approval"]
fn read_only() {
    let reference = SecretReference::new(required("OP_SDK_REFERENCE")).expect("valid reference");
    let vault = VaultId::new(required("OP_SDK_VAULT_ID"));
    let item = ItemId::new(required("OP_SDK_ITEM_ID"));
    let mut client = Client::builder(required("OP_SDK_ACCOUNT"))
        .integration_name("Rust SDK read-only verification")
        .build()
        .expect("Desktop App authorization");

    let vaults = client.vaults().list().expect("list vaults");
    assert!(vaults.iter().any(|entry| entry.id == vault));
    let items = client.items().list(&vault).expect("list items");
    assert!(items.iter().any(|entry| entry.id == item));
    let fetched = client.items().get(&vault, &item).expect("read item");
    assert!(fetched.id == item && fetched.vault_id == vault);
    let batch = client
        .items()
        .get_all(&vault, std::slice::from_ref(&item))
        .expect("read items");
    assert!(matches!(&batch.individual_responses[..], [entry]
        if entry.error.is_none() && entry.content.as_ref().is_some_and(|entry| entry.id == item)));

    let single = client
        .secrets()
        .resolve(&reference)
        .expect("resolve reference");
    let batch = client
        .secrets()
        .resolve_all(&[reference.clone(), reference])
        .expect("resolve references");
    assert!(
        batch.len() == 2
            && batch
                .iter()
                .all(|value| value.expose_secret() == single.expose_secret())
    );
    drop(client);
}

#[test]
#[ignore = "requires explicitly denying the new integration in the Desktop App"]
fn authorization_denied() {
    let result = Client::builder(required("OP_SDK_ACCOUNT"))
        .integration_name("Rust SDK authorization denial verification")
        .build();

    match result {
        Err(Error::AuthorizationDenied) => {}
        Err(error) => panic!("expected an authorization denial, got {error}"),
        Ok(_) => panic!("expected the user to deny authorization"),
    }
}
