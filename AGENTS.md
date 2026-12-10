# Repository Guidelines

## プロジェクト構成

- `crates/type-safe-onepassword-sdk-unofficial/` は、1Password Desktop App と連携する同期 SDK ラッパーです。クライアントの設定と上流 SDK との接続処理は `src/` に、シークレット・アイテム・Vault の API ハンドルは `src/api/` にあります。
- `crates/type-safe-onepassword-sdk-unofficial-types/` には、型付き ID、シークレット参照、Serde モデルがあります。Desktop IPC から独立して利用できます。`tests/fixtures/` には、合成データを使った Go と JavaScript の wire キャプチャがあります。
- `crates/playground/` はローカルでの試行用バイナリです。環境変数で設定できるサンプルは SDK クレートの `examples/resolve.rs` を参照してください。互換性の詳細は `docs/sdk-compatibility.md` にあります。

## ビルドと開発

Rust 1.88 以降を使い、ワークスペースのルートで次のコマンドを実行してください。CI は macOS と Ubuntu で Rust の安定版と 1.88 を検証します。

- `cargo build --workspace` でワークスペースをビルドします。
- `cargo fmt --all -- --check` で書式を検査し、`cargo fmt --all` で整形します。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` で CI と同じ静的解析を実行します。
- `cargo test --workspace --all-features` で自動テストを実行します。
- `cargo doc --workspace --no-deps` で API ドキュメントを生成します。
- `cargo run -p type-safe-onepassword-sdk-unofficial --example resolve` で Desktop App 連携のサンプルを実行します。README に従って Desktop App を設定し、`OP_SDK_ACCOUNT` と `OP_SDK_REFERENCE` を指定してください。

## コーディング規約とテスト

Rust 2024 エディションを使い、インデントは rustfmt に従ってスペース 4 つとします。モジュール名と関数名には `snake_case`、型名には `UpperCamelCase` を使ってください。生の JSON は上流 SDK との境界に留め、公開 API では型付き ID と参照を使ってください。

テストには Rust 標準のテストハーネスを使い、`sdk_response_captures_decode` のように検証内容がわかる名前を付けてください。wire 互換性の回帰テストは、合成フィクスチャを使って型クレートの `tests/wire.rs` に追加してください。CI にカバレッジ率の下限はありません。通常はスキップされる Desktop 実機テストには、`desktop-tests` 機能、設定済みアカウント、手動での承認または拒否が必要です。`docs/sdk-compatibility.md` に従い、使い捨てのテストデータを使ってください。認証情報やシリアライズ済みのシークレット値をフィクスチャやログに残さないでください。

## コミットとプルリクエスト

コミットの件名は短くし、変更内容を動詞で表してください。プルリクエストには変更の概要、関連 Issue へのリンク、実行したチェックを記載してください。公開 API や wire 互換性への影響を明記し、Desktop 実機で検証した場合は結果を別途記載してください。
