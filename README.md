# type-safe-onepassword-sdk-unofficial

1Password Desktop App と連携する Rust ライブラリです。サードパーティー製の型安全なラッパーで、認証、IPC、FFI、セッション管理には非公式の [onepassword-sdk-unofficial](https://github.com/opz-rs/onepassword-sdk-unofficial) を使います。1Password 公式 SDK とは独立したプロジェクトです。

## インストール

macOS または Linux で 1Password Desktop App に接続するアプリには SDK クレートを追加します。型付き ID、シークレット参照、Serde モデルも SDK から利用できます。 [SDK の API リファレンス](https://docs.rs/type-safe-onepassword-sdk-unofficial)

```bash
cargo add type-safe-onepassword-sdk-unofficial
```

Desktop App との接続が不要で、型や JSON の読み書きだけを使う場合は型クレートを追加します。 [型クレートの API リファレンス](https://docs.rs/type-safe-onepassword-sdk-unofficial-types)

```bash
cargo add type-safe-onepassword-sdk-unofficial-types
```

```rust
use type_safe_onepassword_sdk_unofficial_types::SecretReference;

let reference: SecretReference = "op://ExampleVault/ExampleItem/password".parse()?;
```

## Desktop App の設定

1. 1Password Desktop App にサインインしてロックを解除します。
2. **Settings → Developer → Integrate with the 1Password SDKs → Integrate with other apps** を有効にします。
3. 対象のアカウントを指定し、Desktop App のプロンプトでアクセスを承認します。参照は対象フィールドの **Copy Secret Reference** から取得できます。[Desktop App 連携手順](https://pkg.go.dev/github.com/1password/onepassword-sdk-go@v0.5.0)

## Desktop App からシークレットを読み取る

`OP_SDK_ACCOUNT` に連携するアカウントの識別子を、`OP_SDK_REFERENCE` に **Copy Secret Reference** で取得した参照を設定して実行します。

```rust
use type_safe_onepassword_sdk_unofficial::{Client, SecretReference};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let account = std::env::var("OP_SDK_ACCOUNT")?;
    let reference: SecretReference = std::env::var("OP_SDK_REFERENCE")?.parse()?;

    let mut client = Client::builder(account)
        .integration_name("my-rust-app")
        .integration_version("0.1.0")
        .build()?;

    let _secret = client.secrets().resolve(&reference)?;
    Ok(())
}
```

`SecretString::expose_secret()` は利用時にだけ平文を借用します。クライアントを保持すると同じセッションを再利用できます。期限切れ時の一度の再認証と再試行、Drop 時の解放は上流 SDK が管理します。

## 対応 API

| ハンドル | メソッド |
|---|---|
| `client.secrets()` | `resolve`, `resolve_all` |
| `client.items()` | `list`, `get`, `get_all`, `create`, `create_all`, `put`, `delete`, `delete_all`, `archive` |
| `client.vaults()` | `list` |

- `VaultId`、`ItemId` などで異なる ID の取り違えをコンパイル時に防ぎます。ID は不透明な文字列です。`SecretReference` はスキーム、セグメント、サイズをローカルで検査します。照合やアクセス権のチェックは Desktop App が行います。
- `ItemCreateParams` と読み取り・全置換用 `Item` を使い分けます。アイテムのバッチ応答には各結果とエラー分類が残ります。上流の `resolve_all` は、個別の解決が失敗すると一括エラーを返します。
- `SecretString` と `SecretBytes` は Debug をマスクし、保持バッファを破棄時に消去します。Serde でアイテムや作成パラメーターをシリアライズすると、平文を含む wire データが生成されます。FFI の安全性と上流の JSON・IPC バッファの扱いは依存 SDK に委譲しています。

## 対応環境と制限

両クレートとも Rust 1.88 以降を対象とします。SDK の Desktop App 接続は macOS と Linux 向けです。macOS arm64 で crates.io 版の上流 SDK を使ったビルドを確認済みです。両 OS の Desktop App 認証済み動作と Linux 上のローカル実行は未確認です。Windows 用の Desktop App transport、Service Account、Wasm バックエンドは対象外です。

メソッドは同期 API です。macOS / Linux のクライアントはスレッド間で移動・共有できません。アイテム一覧のフィルター、Vault 一覧のオプション、ファイル専用 API、任意の Core API 呼び出しは上流 0.3.1 の公開インターフェースにありません。書き込み後に型変換エラーが返った場合は、アイテムの実状態を確認してから再試行してください。

## 互換性テスト

認証不要の Go・JavaScript 合成フィクスチャの再生成方法、Rust の上流 SDK を含む検証手順、Desktop App 実機テストの実行方法は [互換性テストの手順](docs/sdk-compatibility.md) を参照してください。

## ライセンス

MIT License。
