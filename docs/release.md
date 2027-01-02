# Windows x64 版のリリースチェックリスト

## マージ前

- [ ] 既存の安定版タグより大きい `X.Y.Z` を選ぶ。`Cargo.toml` の `[package].version` と `Cargo.lock` の `stella` のバージョンをそろえ、開発 PR で `develop` に取り込む。タグは公開処理が作成する。
- [ ] 同じリポジトリの `develop` から `main` へリリース PR を作り、配布対象の変更点と [Windows 実機での確認結果](testing.md#windows-実機)を記載する。
- [ ] 最新の PR 差分を確認し、`Windows x64` と `Release validation` の成功を確認する。PR 作成後に `develop` に入った変更も配布対象になる。
- [ ] リリース担当者が **Create a merge commit** を選んで手動でマージする。

## マージ後

- [ ] GitHub Releases で `vX.Y.Z` が対象のマージコミットを指し、リリースノート、Windows x64 の ZIP、SHA-256 ファイルが公開されたことを確認する。
- [ ] 公開に失敗した場合は **Release** の実行を確認する。一時的な失敗なら同じ実行を再試行する。タグや下書きが別コミットを指す場合は、バージョンと公開履歴を確認する。コードの修正が必要なら `develop` に取り込み、新しいバージョンでリリースする。
