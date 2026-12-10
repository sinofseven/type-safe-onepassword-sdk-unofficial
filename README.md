# type-safe-onepassword-sdk-unofficial

[日本語](https://github.com/sinofseven/type-safe-onepassword-sdk-unofficial/blob/master/README_ja.md)

**A type-safe Rust wrapper around `onepassword-sdk-unofficial`, the unofficial Rust SDK for 1Password.** This third-party project adds a synchronous API for resolving secrets, managing items, and listing vaults through the 1Password Desktop App. [Upstream SDK on GitHub](https://github.com/opz-rs/onepassword-sdk-unofficial)

The wrapper provides typed IDs, validated secret references, and Serde models. It delegates Desktop App authentication, session management, IPC, and FFI to `onepassword-sdk-unofficial` (pinned to version `0.3.1`).

## Installation

Both crates require Rust 1.88 or later. To connect to the 1Password Desktop App on macOS or Linux, add the SDK crate from crates.io. Run this from your application directory.

```sh
cargo add type-safe-onepassword-sdk-unofficial@0.3.1-rev.1
```

The SDK crate re-exports the types. For typed IDs, secret references, or Serde models on their own, add the types crate. It works independently of the Desktop App and the upstream SDK.

```sh
cargo add type-safe-onepassword-sdk-unofficial-types@0.3.1-rev.1
```

## Resolve a secret

1. Sign in to the 1Password Desktop App and unlock it.
2. Enable **Settings → Developer → Integrate with the 1Password SDKs → Integrate with other apps**. [1Password Desktop App setup](https://pkg.go.dev/github.com/1password/onepassword-sdk-go@v0.5.0#readme-option-1-1password-desktop-app)
3. Set `OP_SDK_ACCOUNT` to the account identifier recognized by the Desktop App, such as `my.1password.com`. On the field you want to read, select **Copy Secret Reference** and set `OP_SDK_REFERENCE` to the resulting `op://` reference.
4. Run the example from this repository and approve the access prompt in the Desktop App.

```sh
cargo run -p type-safe-onepassword-sdk-unofficial --example resolve
```

```rust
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
```

Keep the same `Client` for multiple calls to reuse its session. Call `SecretString::expose_secret()` when you need to borrow the plaintext.

## API

| Handle | Methods |
| --- | --- |
| `client.secrets()` | `resolve`, `resolve_all` |
| `client.items()` | `list`, `get`, `get_all`, `create`, `create_all`, `put`, `delete`, `delete_all`, `archive` |
| `client.vaults()` | `list` |

- `VaultId` and `ItemId` prevent accidental ID mix-ups at compile time. `SecretReference` validates the reference format locally. The Desktop App resolves references and checks permissions.
- Use `ItemCreateParams` to create an item and `Item` to read or fully replace one. Item batch responses retain per-item results and error categories. `resolve_all` returns a single error if any reference fails to resolve.
- `SecretString` and `SecretBytes` redact their `Debug` output and zeroize the buffers they own on drop. Serializing items or creation parameters with Serde can produce plaintext secret values.
- If a write returns a model conversion error, check the item's state before retrying. The write may already have succeeded.

Generate the API documentation for both crates with `cargo doc --workspace --no-deps --open`.

## Platform support and compatibility

The wrapper targets Desktop App integration on macOS and Linux. Its synchronous client stays on the thread where it was created. Windows transport, Service Accounts, and WebAssembly are outside the supported scope. The upstream `0.3.1` public API provides no item list filters, vault list options, dedicated file API, or arbitrary Core API calls.

The workspace was built with the crates.io version of the upstream SDK on macOS arm64. Authenticated Desktop App behavior on macOS and Linux, and local execution on Linux, remain unverified.

See the [SDK compatibility guide (Japanese)](https://github.com/sinofseven/type-safe-onepassword-sdk-unofficial/blob/master/docs/sdk-compatibility.md) for the synthetic Go and JavaScript wire fixtures, upstream SDK checks, and manual Desktop App tests.

## License

[MIT](LICENSE)
