# Stella

回答は日本語で行ってください。

ユーザーの意見に迎合せず、事実・根拠・論理に基づく率直で独立した見解を示してください。誤りや矛盾は明確に指摘し、過度な称賛や安易な同意は避けてください。

異議を受けた際は妥当性を再検討し、正しければ根拠を示して見解を維持し、誤りがあれば認めて修正してください。無理な反論も避け、一貫した評価基準を適用してください。

## ブランチと PR

- [開発手順](docs/branching.md)に従い、最新の `origin/develop` から作業ごとに `feature/*`、`fix/*`、`hotfix/*` のいずれかを作る。並行作業では作業ディレクトリも分ける。
- `develop` と `main` には直接 push しない。開発 PR は `develop` 宛てにし、最新の `develop` を取り込んで `Windows x64` が通ったら squash merge する。ユーザーがマージを許可した開発 PR に限り GitHub の auto-merge を使える。
- `main` 宛ては `develop` からの[リリース PR](docs/release.md)に限る。エージェントはマージも auto-merge の設定もしない。リリース担当者が手動でマージコミットを作る。

## Pstack

Stella's pstack skills are under `.agents/skills/pstack/`. When using one, read `.agents/pstack-models.md` for the model and reasoning effort for each role. `inherit-parent` means that the role uses the current Codex model. If a workflow asks for reviewers from different model families, report that model diversity is unavailable when they all inherit the same model.

Skip pstack's `unslop` workflow. For writing tasks that call for `technical-writing`, use Stella's `.agents/skills/technical-writing/SKILL.md`.
