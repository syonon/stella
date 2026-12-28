# Stella — ARK: Survival Ascended サーバー管理ツールの初期調査

対象は ARK: Survival Ascended（ASA）。旧作の ARK: Survival Evolved（ASE）の手順は流用しない。以下は公開資料に基づく調査で、実機検証と技術選定は未実施。

## Windows と Linux で何を動かすか

| 対象 | Windows | Linux |
| --- | --- | --- |
| 管理画面 | Rust + GPUI Kit が候補 | GUI なし。Windows から遠隔管理 |
| 管理処理 | Rust でプロセスとファイルを操作 | SSH 経由で systemd とファイルを操作する案 |
| ASA 専用サーバー本体 | 配布されている Win64 実行ファイル | Windows 版を Proton または Wine 経由で実行する運用例あり |

[SteamDB の対応 OS](https://steamdb.info/app/2430930/) は Windows。[配布内容](https://steamdb.info/app/2430930/depots/) にある Linux 用 Steamworks SDK はサーバー本体とは別。実行ファイルは [SteamDB の変更履歴](https://steamdb.info/patchnotes/22879490/) で確認できる。

## Linux の運用方針

VPS と自宅サーバーの両方を対象とし、Docker は使わない。初回は systemd が動作する Linux に SteamCMD、Proton、Xvfb を直接導入する案。[Proton と Xvfb を systemd から起動する事例](https://zenn.dev/kyb/articles/2213ecd24bdc29) がある。Xvfb は仮想ディスプレイで、管理用デスクトップは不要。

### SSH 接続の設計案

Windows から Linux の SSH ポートに到達できれば、設置場所に応じた管理処理の分岐は不要。接続先にはホスト名または IP、ポート、ユーザー名、認証鍵の参照を登録する。

| 利用環境 | 推奨する接続先 |
| --- | --- |
| VPS | VPN 内のアドレス、または接続元を制限した公開 SSH のホスト名 |
| 自宅 LAN 内 | サーバーの LAN 内アドレスまたはホスト名 |
| 外出先から自宅へ | VPN 内のアドレスまたはホスト名 |

VPN は任意。例えば [Tailscale](https://tailscale.com/docs/reference/faq/firewall-ports) は通常、手動のポート開放なしで接続できる。Stella は VPN の設定を行わず、確立済みの経路で通常の SSH を使う。プレイヤー向けのゲーム用 UDP の到達性は別途確認する。

[OpenSSH の仕様](https://man.openbsd.org/ssh) を参考に、専用ユーザーの公開鍵認証を推奨する。初回はホスト鍵の指紋を別経路で照合し、変更時は自動接続を止める。RCON の転送先は Linux 側のループバックとし、外部からの直接接続をファイアウォールで遮断する。

## 管理機能と操作先

| 機能 | 調査で確認した内容 | Stella での扱い案 |
| --- | --- | --- |
| 導入・更新 | 専用サーバーの Steam App ID は `2430930`。AMP は匿名ログインを使用 | 両 OS で SteamCMD を使い、Linux では Windows 版を取得する。更新の二重実行を防ぐ |
| 起動 | `ShooterGame/Binaries/Win64/ArkAscendedServer.exe`。マップ指定例は `TheIsland_WP` | プロセスまたは systemd サービスの起動と RCON 応答を別々に表示 |
| 接続 | 設定例はゲーム用 UDP 7777、管理用 TCP 27020。RCON は有効化が必要 | ポートは変更可能にする。管理用ポートのインターネット公開を前提にしない |
| 保存・停止 | RCON で `SaveWorld` を送る例があり、AMP の終了コマンドは `DoExit` | 保存完了を確認できる条件を調べ、終了後にプロセス停止を確認。タイムアウト時は更新を中断 |
| 設定 | `ShooterGame/Saved/Config/WindowsServer/` 配下の `GameUserSettings.ini` と `Game.ini`。Linux での直接起動時のパスは要確認。後者は未作成の場合あり | 最初は参照のみ。編集時は未知の項目、重複キー、コメントを保持できるか試験 |
| MOD | 起動引数の例は `-mods=12345,67891` | ID と順序を保持。初回取得中の起動時間を計測 |
| バックアップ | `SaveWorld` はワールドのディスク保存 | 停止後にセーブ、プレイヤー、トライブ、設定を別領域へ複製。別のテスト環境で復元を確認 |

根拠は [ARK Wiki の専用サーバー構築手順](https://ark.wiki.gg/wiki/Dedicated_Server_Setup)、[SaveWorld の説明](https://ark.wiki.gg/wiki/Cheat#SaveWorld)、[AMP の起動・終了設定](https://github.com/CubeCoders/AMPTemplates/blob/main/ark-sa.kvp)、[Linux コンテナの設定例](https://github.com/mschnitzer/ark-survival-ascended-linux-container-image)。上記のポートは設定例であり、ネットワーク構成ごとの必要ポートは接続試験で確認する。

## Rust と GPUI Kit の評価

[Longbridge の GPUI Kit](https://github.com/longbridge/gpui-kit) は Windows と Linux を対象とし、仮想スクロール対応の表、フォーム部品、テーマを提供する。ソースコードは Apache-2.0。公式 README の依存指定は `gpui-kit = "1"`。サーバー一覧、設定フォーム、ログ表示を作る候補として有力。

採用前に Windows で日本語 IME、拡大率変更、大量ログ追記時のスクロール、配布用ビルドの起動を試す。

Rust の [rcon](https://docs.rs/rcon/latest/rcon/struct.Connection.html) は Tokio に対応するが、標準の接続方法では Minecraft 用の互換処理が有効になる。[Builder](https://docs.rs/rcon/latest/rcon/struct.Builder.html) での設定を含め、ASA で認証、空応答、複数行応答、切断時の挙動を試す。[ChronosWS/asma](https://github.com/ChronosWS/asma) は Rust + iced で作られた既存の ASA 管理ツール。Windows 向け配布と RCON 実装があり、比較対象になる。

## Windows GUI からの操作案

- Windows 上の ASA はローカルで管理する想定。
- Linux 上の ASA は SSH 経由で systemd の状態確認と起動を行い、設定ファイルは SFTP で扱う。操作権限は対象サービスと必要なファイルに限定する。
- ゲーム内の保存や終了指示には RCON を使う。Linux 側の RCON は外部公開せず、SSH トンネルを通す。正常終了時に systemd が意図せず再起動しないことを確認する。
- Windows GUI を閉じても Linux 側は稼働を続ける。SSH 切断時は状態不明と表示し、再接続時に状態を取り直す。初回検証に Stella 専用の常駐プロセスは設けない。

## 最初の検証計画

1. Windows と Linux にテスト用サーバーを用意し、Linux は VPS と自宅 LAN の両方で SSH 接続と切断後の再接続を確認する。各環境で MOD を使わず同じマップを起動する。サーバービルド、OS、Linux 側の Proton のバージョンを記録する。
2. Rust から稼働状態と RCON 接続を確認する。パスワード誤りや RCON 無効でも「停止中」と誤判定せず、認証情報がログに残らないことを確かめる。
3. ゲーム内で変更を加え、保存、正常停止、再起動後に変更が残ることを確認する。保存中のログとファイル更新時刻を記録し、完了判定の根拠を探す。
4. GPUI Kit で 1 台分の状態、ログ、保存・停止操作だけを試作する。処理中も画面操作ができ、二重に停止要求を送らないことを確認する。
5. 停止中のバックアップと別環境への復元を検証してから、自動更新、INI 編集、MOD 管理、複数マップのクラスタ管理へ対象を広げる。
