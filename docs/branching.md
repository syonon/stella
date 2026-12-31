# 並行開発と PR

既定ブランチは `main`。開発は最新の `origin/develop` から始める。機能追加は `feature/*`、不具合修正は `fix/*`、緊急修正は `hotfix/*` で進める。緊急修正も `develop` に取り込み、[リリース PR](release.md) で `main` に反映する。

## 作業を分ける

1 件の変更につき 1 ブランチと 1 PR を使う。複数のエージェントが並行して作業するときは、担当ファイルを決めてから、それぞれ別の worktree で作業する。次の例では、ログ検索の開発と設定の修正を同時に進める。

```powershell
git fetch origin
git worktree add --no-track -b feature/log-search ../stella-log-search origin/develop
git worktree add --no-track -b fix/settings ../stella-settings origin/develop
```

同じ箇所を変更する場合は、先に取り込む PR を決める。後続の作業では、先行 PR のマージ後に最新の `origin/develop` を取り込む。

## develop に取り込む

1. 作業用の worktree で[変更に応じたテスト](testing.md)を実行する。変更をコミットし、`git push -u origin HEAD` で作業ブランチを送る。
2. GitHub のマージ先に `develop` を選ぶ。GitHub CLI では `gh pr create --base develop` を使う。[テンプレート](../.github/pull_request_template.md)に目的、変更内容、影響範囲、検証結果を書く。
3. 別の PR が先に入ったら、作業ブランチで `git fetch origin`、`git merge origin/develop` を実行する。競合があれば解消し、テストをやり直して push する。
4. 最新の `develop` を取り込んだ状態で必須チェック `Windows x64` が成功したら、**Squash and merge** を選ぶ。マージを許可された開発 PR では、同じ方式で GitHub の auto-merge を有効にできる。待機中に `develop` が進んだ場合も手順 3 に戻る。

## GitHub の設定

リポジトリ管理者は既定ブランチを `main` にし、squash merge、merge commit、auto-merge を有効にする。両ブランチで PR を必須にし、直接 push、強制 push、ブランチ削除を禁止する。

| マージ先 | 必須チェック | マージ方法 |
| --- | --- | --- |
| `develop` | `Windows x64`。Require branches to be up to date before merging を有効にする | squash merge |
| `main` | `Windows x64` と `Release validation` | リリース担当者が手動で merge commit を作成 |

`main` にだけ残るリリースのマージコミットを毎回 `develop` に取り込まずに済むよう、ブランチの最新化を必須にするのは `develop` に限る。
