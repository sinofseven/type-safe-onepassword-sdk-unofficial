#![forbid(unsafe_code)]

use type_safe_onepassword_sdk_unofficial::{
    Client, ItemFieldDetails, ItemFieldType, ItemId, VaultId,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let account = std::env::var("OP_SDK_ACCOUNT")?;
    let vault = VaultId::new(std::env::var("OP_SDK_VAULT_ID")?);
    let item_id = ItemId::new(std::env::var("OP_SDK_ITEM_ID")?);
    let field_id = std::env::var("OP_SDK_FIELD_ID")?;
    let mut client = Client::builder(account)
        .integration_name("Rust SDK TOTP example")
        .build()?;

    let item = client.items().get(&vault, &item_id)?;
    let field = item
        .fields
        .iter()
        .find(|field| field.id.as_str() == field_id && field.field_type == ItemFieldType::Totp)
        .ok_or("TOTP field not found")?;
    let code = match &field.details {
        Some(ItemFieldDetails::Otp { content }) => content.code.as_ref(),
        _ => None,
    }
    .ok_or("SDK response did not include a computed TOTP code")?;

    // Print the current code for interactive use.
    println!("{}", code.expose_secret());
    Ok(())
}
