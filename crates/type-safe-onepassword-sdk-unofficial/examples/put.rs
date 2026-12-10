#![forbid(unsafe_code)]

use type_safe_onepassword_sdk_unofficial::{Client, ItemFieldType, ItemId, SecretString, VaultId};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let account = std::env::var("OP_SDK_ACCOUNT")?;
    let vault = VaultId::new(std::env::var("OP_SDK_VAULT_ID")?);
    let item_id = ItemId::new(std::env::var("OP_SDK_ITEM_ID")?);
    let mut client = Client::builder(account)
        .integration_name("Rust SDK item example")
        .build()?;
    let mut items = client.items();

    // Put replaces the whole item. Fetch it first to preserve its current
    // version and the fields that this example leaves as they are.
    let mut item = items.get(&vault, &item_id)?;
    item.title = "Rust SDK example (updated)".into();

    // Match the concealed credential field created by the create example.
    let credential = item
        .fields
        .iter_mut()
        .find(|field| {
            field.id.as_str() == "credential" && field.field_type == ItemFieldType::Concealed
        })
        .ok_or("item has no concealed credential field")?;
    credential.value = SecretString::new("example-api-key-updated");

    let updated = items.put(&item)?;
    println!(
        "Updated item {} (version {})",
        updated.id.as_str(),
        updated.version
    );

    Ok(())
}
