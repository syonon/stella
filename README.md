# Stella

ARK: Survival Ascended 専用サーバーの設定と運用を支援する Windows アプリ。初版の方針は [技術選定とアーキテクチャ案](docs/architecture.md) を参照。

## 配布版の起動

`stella.exe` を開いたときに「VCRUNTIME140.dll が見つからない」と表示されたら、Microsoft 公式の [Visual C++ v14 再頒布可能パッケージ（x64）](https://aka.ms/vc14/vc_redist.x64.exe) をインストールしてから、Stella をもう一度起動する。

## Windows x64 の開発環境

1. Visual Studio Installer で、このリポジトリの `.vsconfig` をインポートする。Build Tools 2022 単体で MSVC、Windows SDK、CMake がそろう。Visual Studio 2022 が導入済みの場合は、そのインストールに構成を適用できる。[構成ファイルをインポートする方法](https://learn.microsoft.com/visualstudio/install/import-export-installation-configurations)
2. [公式インストーラー](https://rust-lang.org/tools/install/)で rustup をインストールする。
3. スタートメニューから **Developer PowerShell for VS 2022** を開き、Stella のルートで以下を実行する。`rustup show` の初回実行時に、`rust-toolchain.toml` に従って stable の MSVC ツールチェーンと rustfmt、Clippy がそろう。

   ```powershell
   rustup show
   rustc -vV
   cargo --version
   cmake --version
   ```

`rustc -vV` の `host` が `x86_64-pc-windows-msvc` で、Rust が 1.100 以上なら GPUI Kit の Rust 要件を満たす。古い stable が選択されている場合は `rustup update stable-x86_64-pc-windows-msvc` で更新する。[GPUI Kit の導入要件](https://gpui-kit.com/docs/installation/)

## ビルドと検証

リポジトリのルートで以下を実行する。GitHub Actions で実行する項目は[テスト方針](docs/testing.md)を参照。

```powershell
.\scripts\verify.ps1 -Fast  # 書式と型を確認
.\scripts\verify.ps1        # 書式、Clippy、全テスト
.\scripts\verify.ps1 -Full  # 標準の検証に変更分類と Hook のテスト、通常ビルド、起動確認を追加
```

GUI のビルドを省いて設定検証とログ処理だけを試す場合は `cargo test --locked -p stella-core` を使う。個別に実行する場合、以下のコマンドは既定でアプリと Core の両方を対象にする。

```powershell
cargo build --locked
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
```

依存クレートを変更した場合は、Cargo が更新した `Cargo.lock` を `Cargo.toml` と一緒にコミットする。

開発 PR は `develop` 宛てに作る。Windows 版の配布は[リリースチェックリスト](docs/release.md)を参照。

### 開発用 Hook

[Codex](.codex/hooks.json) と [Claude Code](.claude/settings.json) のプロジェクト設定に編集後の整形と作業終了時の検証を登録している。初回は Hook の内容を確認する。Codex では [`/hooks`](https://learn.chatgpt.com/docs/hooks) で両方の定義を信頼すると有効になる。

Git の `pre-commit` は別途有効にする。新規の単独クローンで既存の Hook がない場合は `git config --local core.hooksPath .githooks` を実行する。複数の作業ツリーがある場合、`--local` の設定は共有される。適用先は `git config --show-origin --get core.hooksPath` で確認できる。[検査内容と制限](docs/testing.md#開発用-hook)も参照。

### Windows Sandbox で配布版を試す

Windows Sandbox を有効にした Windows x64 で、リポジトリのルートから実行する。

```powershell
cargo build --release --locked
powershell -NoProfile -ExecutionPolicy RemoteSigned -File .\sandbox\prepare.ps1
```

生成された `sandbox\stella-test.wsb` を開き、Sandbox のデスクトップにある `Stella` フォルダーから `stella.exe` を起動する。
