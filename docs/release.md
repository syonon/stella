# Windows x64 版のリリース

リリース担当者が `develop` から `main` への PR を手動でマージすると、GitHub Actions がそのマージコミットから配布版を作成し、GitHub Releases に公開する。

## バージョンを更新する

1. `git fetch origin --tags` でタグを取得する。`git tag --list 'v*' --sort=-version:refname` で既存の安定版を確認し、どの安定版よりも大きい `X.Y.Z` を選ぶ。
2. 最新の `origin/develop` から作業ブランチを作る。例えば `0.2.0` を配布するなら `git switch --no-track -c fix/version-0.2.0 origin/develop` を実行する。
3. `Cargo.toml` の `[package]` の `version` を `"0.2.0"` のように `v` なしで更新する。`cargo check` を実行し、`git diff -- Cargo.toml Cargo.lock` で両方の `stella` のバージョンが一致し、意図しない依存関係の変更がないことを確認する。
4. 両ファイルを一緒にコミットし、[開発 PR](branching.md) で `develop` に取り込む。タグは公開処理が作成する。

## リリース PR をマージする

1. 同じリポジトリで、マージ先を `main`、マージ元を `develop` にして PR を手動で作成する。タイトルの例は `chore(release): v0.2.0`。配布対象の変更点と [Windows 実機での確認結果](testing.md#windows-実機)を記載する。
2. `Windows x64` と `Release validation` の成功を確認する。後者はマージ元、バージョン、配布用 ZIP の作成と展開後の起動を検証する。PR を開いた後に `develop` が進むと、その変更も配布対象に入る。マージ前に最新の差分とチェック結果を確認する。
3. リリース担当者が **Create a merge commit** を選んで手動でマージする。auto-merge、squash、rebase は使わない。

## 公開結果を確認する

公開処理は Windows x64 で配布用 ZIP を作り、展開した `stella.exe --smoke-test` で辞書の読み込みとログの受信を確認する。GitHub Releases で `vX.Y.Z` のタグが対象のマージコミットを指し、リリースノート、ZIP、SHA-256 ファイルが公開されていることを確認する。

次の例では、ダウンロードした 2 ファイルを同じフォルダーに置き、PowerShell で ZIP のハッシュを照合する。結果が `True` なら一致している。

```powershell
$zip = 'stella-v0.2.0-windows-x64.zip'
$expected = ((Get-Content -Raw "$zip.sha256").Trim() -split '\s+')[0]
(Get-FileHash -Algorithm SHA256 $zip).Hash -eq $expected
```

## 公開に失敗した場合

GitHub Actions で対象の **Release** の失敗箇所とマージコミットを確認する。一時的な失敗なら同じ実行の **Re-run all jobs** を選ぶ。同じコミットの下書きから再開でき、公開済みのリリースは再公開しない。別のコミットに対応するタグや下書きがある場合は上書きせず、バージョンと公開履歴を確認する。

コードの修正が必要なら、`fix/*` または `hotfix/*` から `develop` に修正を取り込み、新しいバージョンでリリース手順を繰り返す。
