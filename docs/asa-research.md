# Stella — ARK: Survival Ascended サーバー管理ツールの初期調査

対象は ARK: Survival Ascended（ASA）の専用サーバーとし、旧作 ARK: Survival Evolved（ASE）の手順は流用しない。本資料は公開情報に基づく初期調査の記録であり、現在の計画と仕様は [開発計画](../plan.md) と [アーキテクチャ案](architecture.md) を正本とする。

## Windows と Linux で何を動かすか

| 対象 | Windows | Linux |
| --- | --- | --- |
| 管理画面 | Rust + GPUI Kit が候補 | GUI なし。Windows から遠隔管理 |
| 管理処理 | Rust でプロセスとファイルを直接操作 | SSH 経由で systemd とファイルを操作する案 |
| ASA 専用サーバー本体 | 配布されている Win64 実行ファイル | Windows 版を Proton または Wine 経由で実行する運用例あり |

ASA 専用サーバーの対応 OS は Windows のみである（[SteamDB のアプリ情報](https://steamdb.info/app/2430930/)）。[デポ一覧](https://steamdb.info/app/2430930/depots/) には Linux 用の Steamworks SDK が含まれるが、Linux 版のサーバー本体は存在しない。配布される実行ファイルは [SteamDB の変更履歴](https://steamdb.info/patchnotes/22879490/) で確認できる。

## Linux の運用方針

VPS と自宅サーバーの両方を対象とし、Docker は使わない。最初は systemd が動作する Linux に SteamCMD、Proton、Xvfb を直接導入する案とする（[Proton と Xvfb を systemd から起動する事例](https://zenn.dev/kyb/articles/2213ecd24bdc29)）。Xvfb で仮想ディスプレイを用意するため、管理用のデスクトップ環境は不要。

### SSH 接続の設計案

Windows から Linux の SSH ポートに到達できれば、サーバーの設置場所ごとに管理処理を分岐させる必要はない。接続先情報にはホスト名（または IP アドレス）、ポート、ユーザー名、認証鍵の参照先を登録する。

| 利用環境 | 推奨する接続先 |
| --- | --- |
| VPS | VPN 内のアドレス、または接続元を制限した公開 SSH のホスト名 |
| 自宅 LAN 内 | サーバーの LAN 内アドレスまたはホスト名 |
| 外出先から自宅へ | VPN 内のアドレスまたはホスト名 |

VPN の利用は任意とする。例えば [Tailscale](https://tailscale.com/docs/reference/faq/firewall-ports) は通常、手動のポート開放なしで接続できる。Stella 自体は VPN の設定を行わず、確立済みの経路上で通常の SSH 接続を使う。なお、プレイヤー向けのゲーム用 UDP ポートの到達性は、管理経路とは別に確認する。

[OpenSSH の仕様](https://man.openbsd.org/ssh) を参考に、専用ユーザーの公開鍵認証を推奨する。初回接続時はホスト鍵の指紋を別経路で照合し、ホスト鍵が変わった場合は自動接続を止める。RCON は SSH トンネル経由で Linux 側のループバックへ接続し、外部からの直接接続はファイアウォールで遮断する。

## 管理機能と操作先

| 機能 | 調査で確認した内容 | Stella での扱い案 |
| --- | --- | --- |
| 導入・更新 | 専用サーバーの Steam App ID は `2430930`。既存管理ツール AMP は匿名ログインを使用 | 両 OS で SteamCMD を使い、Linux でも Windows 版バイナリを取得する。更新の二重実行を防ぐ |
| 起動 | 実行ファイルは `ShooterGame/Binaries/Win64/ArkAscendedServer.exe`。マップ指定例は `TheIsland_WP` | プロセス（または systemd サービス）の稼働状態と、RCON の応答状態を分けて表示する |
| 接続 | 設定例はゲーム用が UDP 7777、RCON が TCP 27020。RCON は明示的な有効化が必要 | ポート番号は変更可能にし、RCON ポートのインターネット公開を前提にしない |
| 保存・停止 | RCON で `SaveWorld` を送る例があり、AMP の終了コマンドは `DoExit` | 保存完了の判定条件を調べ、終了コマンド送信後にプロセス停止まで確認する。タイムアウト時は後続の更新などを中断する |
| 設定 | `ShooterGame/Saved/Config/WindowsServer/` 配下の `GameUserSettings.ini` と `Game.ini`。`Game.ini` は未作成の場合がある。Linux 直接起動時のパスは要確認 | 最初は参照のみ対応する。編集時は未知の項目、重複キー、コメントを保持できるか試験する |
| MOD | 起動引数の例は `-mods=12345,67891` | MOD ID と指定順序を保持する。初回ダウンロードに伴う起動時間の伸びを計測する |
| バックアップ | `SaveWorld` はワールドデータをディスクへ保存するコマンド | サーバー停止後にセーブ、プレイヤー、トライブ、設定を別領域へ複製し、別環境での復元を確認する |

調査の根拠は [ARK Wiki の専用サーバー構築手順](https://ark.wiki.gg/wiki/Dedicated_Server_Setup)、[SaveWorld の説明](https://ark.wiki.gg/wiki/Cheat#SaveWorld)、[AMP の起動・終了設定](https://github.com/CubeCoders/AMPTemplates/blob/main/ark-sa.kvp)、[Linux コンテナの設定例](https://github.com/mschnitzer/ark-survival-ascended-linux-container-image)。表中のポート番号は設定例であり、ネットワーク構成ごとの必要ポートは接続試験で確認する。

## Rust と GPUI Kit の評価

[Longbridge の GPUI Kit](https://github.com/longbridge/gpui-kit) は Windows と Linux を対象とし、仮想スクロール対応の表、フォーム部品、テーマを提供する。ライセンスは Apache-2.0 で、公式 README の依存指定は `gpui-kit = "1"`。サーバー一覧、設定フォーム、ログ表示を実装する GUI 候補として有力である。採用前に Windows 上で日本語 IME、表示倍率の変更、大量ログ追記時のスクロール、配布用ビルドの起動を検証する。

Rust の [rcon](https://docs.rs/rcon/latest/rcon/struct.Connection.html) クレートは Tokio に対応するが、標準の接続処理では Minecraft 向けの互換処理が有効になる。[Builder](https://docs.rs/rcon/latest/rcon/struct.Builder.html) の設定を含め、ASA での認証、空応答、複数行応答、切断時の挙動を試す。

また、[ChronosWS/asma](https://github.com/ChronosWS/asma) は Rust + iced で作られた既存の ASA 管理ツールであり、Windows 向け配布と RCON 実装があるため比較対象になる。

## Windows GUI からの操作案

- Windows 上の ASA は、ローカルのプロセスとファイルを直接操作して管理する。
- Linux 上の ASA は、SSH 経由で systemd サービスの状態確認と起動・停止を行い、設定ファイルは SFTP で読み書きする。操作ユーザーの権限は対象サービスと必要なファイルに限定する。
- ゲーム内の保存や終了指示には RCON を使う。Linux 側の RCON は外部公開せず SSH トンネルを通し、正常終了後に systemd が自動再起動しないことを確認する。
- Windows GUI を閉じても Linux 側のサーバーは稼働を続ける。SSH 切断時は「状態不明」と表示し、再接続時に状態を取り直す。初回検証では Linux 側に Stella 専用の常駐プロセスを置かない。

## 最初の検証計画

1. Windows と Linux（VPS・自宅 LAN）にテスト用サーバーを用意し、Linux への SSH 接続と切断後の再接続を確認する。各環境で MOD を使わずに同じマップを起動し、サーバービルド、OS、Linux 側の Proton のバージョンを記録する。
2. Rust からプロセスの稼働状態と RCON 接続を確認する。パスワード誤りや RCON 無効時に「停止中」と誤判定せず、認証情報がログに出力されないことを確かめる。
3. ゲーム内で変更を加え、保存・正常停止・再起動の後も変更が残ることを確認する。保存中のログとファイル更新時刻を記録し、保存完了を判定できる条件を探る。
4. GPUI Kit で 1 台分の状態表示、ログ表示、保存・停止操作だけを試作する。処理待機中も画面が固まらず、停止要求を二重に送信しないことを確認する。
5. 停止中のバックアップと別環境への復元を検証したうえで、自動更新、INI 編集、MOD 管理、複数マップのクラスタ管理へ対象を広げる。
