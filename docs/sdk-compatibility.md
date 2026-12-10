# SDK 互換性テスト

## フィクスチャを更新する

[scenarios.json](../tools/wire/scenarios.json) に API メソッド、ケース名、順序付き引数、模擬応答を定義します。引数内の `{"$date":"..."}` と `{"$bytes":[...]}` は、JavaScript では `Date` と `Uint8Array`、Go では SDK の型にデコードできる文字列と数値配列に変換します。ケースを追加するときは固定のダミー ID、日時、バイト列を使ってください。

リポジトリのルートで以下を実行します。Python 3.10 以降、Git、Go、Node.js と npm が必要です。CI は Go 1.26 系と Node.js 24 系を使います。初回は公開依存関係を取得します。

```sh
python3 tools/wire/regenerate.py
python3 tools/wire/regenerate.py --check
cargo test --locked -p type-safe-onepassword-sdk-unofficial-types --test wire
python3 -B tools/wire/check_upstream.py
```

生成スクリプトは一時ディレクトリで Go SDK v0.5.0（コミット `1908ee1d1b4f9ccc30a44efde7f3f5ba1d3bb410`）と JavaScript SDK / Core v0.6.0（npm ロックファイル）を使います。各公式 SDK の API を呼び出し、モック Core が受け取った呼び出し名とパラメーターを記録します。同じモックがシナリオで与えた応答を返し、公式 SDK がエラーなく処理できることを確認します。認証情報や Desktop App は不要です。 [Go SDK v0.5.0](https://github.com/1Password/onepassword-sdk-go/tree/1908ee1d1b4f9ccc30a44efde7f3f5ba1d3bb410) · [JavaScript SDK v0.6.0](https://www.npmjs.com/package/@1password/sdk/v/0.6.0)

生成物の `request` は SDK が送ったパラメーターです。`response` は SDK に渡した合成 JSON です。`--check` は JSON の値を比較するため、インデントやオブジェクトのキー順による差分は無視します。SDK を更新するときは固定バージョンとロックファイルを更新し、生成物の差分を確認してから Rust 側の期待値を変更してください。

## 検証範囲

| チェック | 検証する内容 |
|---|---|
| 公式 SDK で再生成 | アイテムの作成・置換・取得・一覧・バッチ操作、Vault の取得・一覧のリクエストと、模擬応答を両 SDK が処理できること |
| Rust の型クレート | 両フィクスチャのケース集合、既知の表現差を除いたリクエスト一致、作成・置換パラメーターの再エンコード、応答の型付きデコード |
| Rust の上流 SDK を含むテスト | 公開ラッパーを呼び、Cargo.lock で解決された `onepassword-sdk-unofficial` のリクエスト外枠とパラメーターを Go の出力に照合し、応答を公開ラッパーで受け取れること |

Rust は添付の書き込みに Go と同じ Base64 を使い、JavaScript の数値配列も読み取れます。空の任意コレクションは Rust と Go の作成リクエストで省略されます。引数なしの Vault 一覧は Go と Rust の上流 SDK が `{"params":null}`、JavaScript が `{}` を送ります。

上流検証は Cargo が解決したソースを一時ディレクトリにコピーして transport モジュールだけを差し替えます。上流が担当する入力検証、リクエスト生成、応答処理を通ります。空バッチは無効な引数として検証し、ラッパーで公開していない一覧オプションと Vault 詳細取得は型クレートで検証します。現行の上流 0.3.1 は Go SDK v0.4.1 相当の Core build `0040102` を指定します。公式 SDK v0.5.0 / v0.6.0 の合成入力で確認できるのは、サンプルに含まれる JSON 契約です。 [上流 0.3.1 ソース](https://docs.rs/crate/onepassword-sdk-unofficial/0.3.1/source/src/lib.rs)

## Desktop App 実機テスト

認証、Desktop IPC、実際の Vault 応答は macOS 上の実機テストで確認します。使い捨ての Vault とダミーのアイテムを用意し、`OP_SDK_ACCOUNT`、`OP_SDK_VAULT_ID`、`OP_SDK_ITEM_ID`、`OP_SDK_REFERENCE` を設定します。読み取りテストのプロンプトは承認し、認証拒否テストのプロンプトは手動で拒否してください。

```sh
cargo test --locked -p type-safe-onepassword-sdk-unofficial --features desktop-tests --test desktop read_only -- --ignored
cargo test --locked -p type-safe-onepassword-sdk-unofficial --features desktop-tests --test desktop authorization_denied -- --ignored
```

認証拒否テストに必要な環境変数は `OP_SDK_ACCOUNT` だけです。実機から取得したデータはフィクスチャやログに保存しないでください。
