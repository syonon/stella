# テスト方針

Windows x64 の標準ランナーは `cargo test --locked` とする。Rust 標準のテスト機能で設定フォームの入力検証とログ検索を確認できる。GPUI の操作には GPUI Kit の `test-support` を使い、非同期テストは Tokio ランタイムとチャネルを使って標準の `#[test]` から実行する。追加のテストフレームワークは導入しない。

## テストツール

| ツール | 判断と理由 |
| --- | --- |
| [cargo-nextest](https://nexte.st/docs/running/) | 標準ランナーは `cargo test` とする。Windows 上で試作のテストを両方のランナーで実行できた。プロセス単位の隔離や分割実行を必要とするテストが増えたら再検討する。 |
| [cargo-mutants](https://mutants.rs/) | 現時点では採用を見送る。ログ保持の条件を反転し、検索の結果を空にする変更を別々に試し、既存テストがどちらも検出した。変異ごとにビルドとテストが必要なので、境界条件の多い処理が増え、テストの抜けを調べる必要が出たら再検討する。 |
| [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) | ローカルで採用する。Windows で設定検証とログ処理の HTML レポートを生成できた。ライブラリの分岐を変更したレビューで `cargo llvm-cov --locked -p stella-core --html` を実行して、未実行の行を確認する。必要に応じて `rustup component add llvm-tools-preview` で計測用のツールを追加する。CI にカバレッジの閾値は設けない。 |

## Windows CI

[CI](../.github/workflows/ci.yml) の必須チェック名は `Windows x64`。ローカルの確認コマンドは [README](../README.md#ビルドと検証) を参照。

| 対象 | 確認項目 |
| --- | --- |
| `develop` 宛ての PR | 標準検証。検証基盤を変更した場合は `-Full`。ルートと `docs/` 以下の Markdown だけの変更なら、`AGENTS.md` を除いて Rust の処理を省く |
| `main` 宛ての PR | `-Full`。必須チェック [`Release validation`](../.github/workflows/release-pr.yml) でマージ元、バージョン、配布用 ZIP の作成と起動を検証する |
| `develop` へのマージ後 | 標準検証。後続の開発 PR が使えるように依存関係をキャッシュする |
| 夜間テスト | `develop` で `-Full` と配布用 ZIP の作成・展開後の起動確認 |

標準検証は [verify.ps1](../scripts/verify.ps1) で書式、Clippy、ワークスペース全体のテストを実行する。`-Full` では [PR の変更分類テスト](../scripts/test-ci-changes.ps1)、[Hook のテスト](../scripts/hooks/test-hooks.ps1)、通常ビルド、ビルドした実行ファイルの `--smoke-test` も実行する。

[差分判定](../scripts/ci-changes.ps1)はワークフロー、検証スクリプト、Cargo と Clippy の設定、制約テストなどの変更をジョブの概要に表示する。削除や移動元も対象に含める。レビュー時は検査項目の削除や適用範囲の縮小がないかを確認する。この通知だけでは承認を必須にできない。

配布用のワークフローや `.github/scripts/` を変更した開発 PR では、[Package](../.github/workflows/package.yml) も実行する。配布用 ZIP の起動確認では、展開した `stella.exe --smoke-test` が設定辞書を読み込み、最初の模擬ログを受信して 30 秒以内に正常終了することを確認する。ウィンドウの表示と操作は Windows 実機で確認する。

夜間テストの定義が既定ブランチ `main` に入ると、毎日 03:17（日本時間）に定期実行が始まる。`main` の Nightly は `develop` の先頭コミットに成功履歴がなければ、`develop` の Nightly を起動する。テスト結果は `develop` 側の実行で確認する。同じコミットを再検証するには **Run workflow** で `develop` を指定する。

## 開発用 Hook

- **PostToolUse** は Codex の `apply_patch` と Claude Code の `Edit`、`Write`、`MultiEdit` で編集した Rust ファイルを整形する。子モジュールはたどらない。整形は対象ファイル全体に及ぶ。構文が不完全な場合は警告を出して編集を続ける。シェル経由の書き込みは対象外。
- **Stop** はステージ済み、未ステージ、未追跡のファイルを調べ、通常は標準検証、検証基盤の変更時は `-Full` を実行する。編集イベントで記録した HEAD からの変更も含める。変更なし、文書のみ、同じセッションで検証に成功した同じ内容は省略する。失敗時は診断をエージェントに返し、自動継続は1回までとする。状態は `target/agent-hooks/` に保存する。
- **pre-commit** は `git diff --cached --check` を実行し、一時ディレクトリに取り出したインデックスの内容に対して `cargo fmt --all -- --check` を実行する。未ステージの編集は検査対象外で、自動ステージもしない。

## 自動テストの対象

- [規約のテスト](../tests/guardrails.rs)で、両パッケージの Lint 継承、必須 Lint の強さ、禁止 API の維持を確認する。各パッケージの `src/`、`tests/`、`examples/`、`benches/` では `#[allow]`、`#![allow]`、`#[ignore]` を禁止する。Lint の例外には対象を絞った `#[expect(..., reason = "...")]` を使う。Clippy は理由の欠落と不要になった例外を検出する。

- `stella-core` で設定値の境界、ログの保持上限、検索中の到着と解除後の表示順を確認する。`compile_fail` テストでは外部からの設定の直接生成とセッション名の書き換えがコンパイルに失敗することを確認する。
- [依存関係のテスト](../tests/architecture.rs)は `cargo metadata` で Core への依存追加を検出する。このテストはアプリ側にあるため、Core だけのテストでは実行されない。
- [Clippy の設定](../clippy.toml)に列挙したファイル操作とプロセス起動を両パッケージで禁止する。`unwrap`、`expect`、`panic!` はテスト内でのみ許可する。禁止 API の検査は列挙した呼び出しに限る。
- Tokio のテストは送信内容と受信側を閉じたときの終了を確認する。待つ対象はメッセージやタスクの終了とし、タイムアウトを設ける。
- GPUI Kit のテストは貼り付けと Enter、保存ボタン、ログの受信と検索結果を確認する。ログはテストからチャネルへ送り、実時間の生成間隔に依存させない。

## Windows 実機

GUI や依存関係を変更したときと配布前に、結果と Windows のバージョンを PR に記録する。

1. 表示倍率 100% と 150% で、テキスト、アイコン、ドームが欠けずに表示されることを確認する。ログが 200 行に達した後も先頭の番号が進むことを確認し、「バックアップ」で検索して一致する新着だけが増えること、検索を解除すると保持中の一覧に戻ることを確認する。
2. ログが流れる間に Microsoft IME で候補表示、変換確定、再変換、貼り付けを試す。変換確定では保存結果が変わらず、「保存」を押すと更新されることを確認する。
3. `cargo build --release --locked` で生成した `stella.exe` を、開発ツールのない Windows x64 のリポジトリ外へコピーして起動する。辞書由来の日本語ラベル、アイコン、ドームを確認し、フォルダーを選択すると表示が更新され、次の選択をキャンセルすると以前のパスが残ることを確認する。起動に再配布物が必要なら、導入前後の結果と配布物の名前を記録する。
