# type-safe-onepassword-sdk-unofficial

[English](README.md)

**1Password の非公式 Rust SDK `onepassword-sdk-unofficial` をラップする型安全な Rust ライブラリです。** このサードパーティー製ラッパーは、1Password Desktop App でシークレットの解決、アイテムの管理、Vault の一覧取得を行う同期 API を提供します。 [上流 SDK の GitHub リポジトリ](https://github.com/opz-rs/onepassword-sdk-unofficial)

ラッパーは型付き ID、形式を検証するシークレット参照、Serde モデルを提供します。Desktop App の認証、セッション管理、IPC、FFI は上流の `onepassword-sdk-unofficial`（バージョン `0.3.1` に固定）が担当します。

## インストール

両クレートとも Rust 1.88 以降が必要です。macOS または Linux で 1Password Desktop App に接続する場合は、アプリケーションのディレクトリで次のコマンドを実行し、crates.io から SDK クレートを追加します。

```sh
cargo add type-safe-onepassword-sdk-unofficial@0.3.1-rev.1
```

SDK クレートは型を再エクスポートします。型付き ID、シークレット参照、Serde モデルだけを使う場合は、型クレートを追加します。型クレートは Desktop App や上流 SDK から独立して使えます。

```sh
cargo add type-safe-onepassword-sdk-unofficial-types@0.3.1-rev.1
```

## シークレットを読み取る

1. 1Password Desktop App にサインインし、ロックを解除します。
2. **Settings → Developer → Integrate with the 1Password SDKs → Integrate with other apps** を有効にします。 [1Password Desktop App の設定手順](https://pkg.go.dev/github.com/1password/onepassword-sdk-go@v0.5.0#readme-option-1-1password-desktop-app)
3. `OP_SDK_ACCOUNT` に Desktop App が認識するアカウント識別子（例 `my.1password.com`）を設定します。読み取り対象のフィールドで **Copy Secret Reference** を選び、取得した `op://` 参照を `OP_SDK_REFERENCE` に設定します。
4. このリポジトリでサンプルを実行し、Desktop App のプロンプトでアクセスを承認します。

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

複数回呼び出す場合は同じ `Client` を保持すると、セッションを再利用できます。平文を借用するときは `SecretString::expose_secret()` を使います。

## 対応 API

| ハンドル | メソッド |
| --- | --- |
| `client.secrets()` | `resolve`, `resolve_all` |
| `client.items()` | `list`, `get`, `get_all`, `create`, `create_all`, `put`, `delete`, `delete_all`, `archive` |
| `client.vaults()` | `list` |

- `VaultId` と `ItemId` により、異なる種類の ID の取り違えをコンパイル時に防げます。`SecretReference` は参照の形式をローカルで検証します。参照の解決とアクセス権の確認は Desktop App が行います。
- アイテムの作成には `ItemCreateParams` を、読み取りや全置換には `Item` を使います。アイテムのバッチ応答には個別の結果とエラー分類が残ります。`resolve_all` は、いずれかの参照を解決できなければ一括でエラーを返します。
- `SecretString` と `SecretBytes` は `Debug` 出力で値を伏せ、破棄時に自身が所有するバッファをゼロ化します。アイテムや作成パラメーターを Serde でシリアライズすると、シークレットの平文が出力に含まれることがあります。
- 書き込みで型変換エラーが返った場合は、再試行の前にアイテムの状態を確認してください。書き込み自体は成功している可能性があります。

両クレートの API ドキュメントは `cargo doc --workspace --no-deps --open` で生成できます。

## 対応環境と互換性

このラッパーは macOS と Linux の Desktop App 連携を対象とします。同期クライアントは作成したスレッドで使用します。Windows 用の transport、Service Account、WebAssembly は対象外です。上流 SDK 0.3.1 の公開 API の範囲には、アイテム一覧のフィルター、Vault 一覧のオプション、ファイル専用 API、任意の Core API 呼び出しは含まれません。

macOS arm64 では crates.io 版の上流 SDK を使ったワークスペースのビルドを確認済みです。macOS と Linux での Desktop App 認証済み動作および Linux 上でのローカル実行は未確認です。

Go・JavaScript の合成 wire フィクスチャ、上流 SDK を含む検証、Desktop App 実機テストの手順は、[SDK 互換性テストの手順](docs/sdk-compatibility.md)を参照してください。

## ライセンス

[MIT](LICENSE)
