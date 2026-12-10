#![forbid(unsafe_code)]

use type_safe_onepassword_sdk_unofficial::{Client, SecretReference};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let account = std::env::var("OP_SDK_ACCOUNT")?;
    let reference: SecretReference = std::env::var("OP_SDK_REFERENCE")?.parse()?;
    let mut client = Client::builder(account)
        .integration_name("Rust SDK example")
        .build()?;
    let _secret = client.secrets().resolve(&reference)?;
    Ok(())
}
