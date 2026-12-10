#![forbid(unsafe_code)]

use type_safe_onepassword_sdk_unofficial::{
    Client, FieldId, ItemCategory, ItemCreateParams, ItemField, ItemFieldType, SecretString,
    VaultId,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let account = std::env::var("OP_SDK_ACCOUNT")?;
    let vault = VaultId::new(std::env::var("OP_SDK_VAULT_ID")?);
    let mut client = Client::builder(account)
        .integration_name("Rust SDK item example")
        .build()?;

    let mut params = ItemCreateParams::new(vault, ItemCategory::ApiCredentials, "Example API key");
    params.fields.push(ItemField::new(
        FieldId::new("credential"),
        "API key",
        ItemFieldType::Concealed,
        SecretString::new("example-api-key"),
    ));
    let item = client.items().create(&params)?;
    println!(
        "Created item {} (version {})",
        item.id.as_str(),
        item.version
    );

    Ok(())
}
