use std::cell::RefCell;

use gpui_kit::{
    AppContext as _, TestAppContext,
    base::{Root, test_support},
    init, size,
    test::TestWindowExt as _,
};
use tokio::sync::mpsc;

use super::*;

#[test]
fn selecting_a_server_updates_the_status_details_and_dome() {
    let mut app = TestAppContext::single();
    app.update(init);
    let handle = app.open_window(size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), |window, cx| {
        let shell = cx.new(|_| Shell::new(AppState::sample(), || mpsc::channel(1).1));
        Root::new(shell, window, cx)
    });

    app.update_window(handle.into(), |_, window, cx| {
        window.click("menu-server", cx);
        assert_eq!(window.find("server-uptime").value(), Some("3日4時間"));
        assert_eq!(window.find("server-memory").value(), Some("11.8 GB"));
        assert!(
            window
                .try_find("stella/domes/the-island-running-l.svg")
                .is_some()
        );

        for id in [
            "server-start",
            "server-restart",
            "server-stop",
            "server-save",
            "server-update",
            "server-open-folder",
            "server-send-announcement",
        ] {
            assert_eq!(window.find(id).disabled(), Some(true), "{id}");
        }

        window.click(("server-row", 4_u64), cx);
        assert_eq!(
            window.find("server-selection").value(),
            Some("センター・建築用")
        );
        assert!(window.try_find("server-uptime").is_none());
        assert_eq!(window.find("server-memory").value(), Some("—"));
        assert!(
            window
                .try_find("stella/domes/the-center-stopped-l.svg")
                .is_some()
        );
        assert!(
            window
                .try_find("stella/domes/the-island-running-l.svg")
                .is_none()
        );

        window.click(("server-row", 2_u64), cx);
        assert!(window.try_find("server-uptime").is_none());
        assert_eq!(window.find("server-memory").value(), Some("10.2 GB"));
        assert_eq!(
            window.find("server-error-reason").value(),
            Some("RCONに接続できません")
        );
        assert_eq!(window.find("server-reconnect").disabled(), Some(true));
        assert_eq!(window.find("server-stop").label(), Some("強制停止"));
        assert!(
            window
                .try_find("stella/domes/scorched-earth-error-running-l.svg")
                .is_some()
        );

        window.click(("server-row", 1_u64), cx);
        assert!(window.try_find("server-uptime").is_none());
        assert_eq!(window.find("server-memory").value(), Some("—"));
        assert_eq!(
            window.find("server-error-reason").value(),
            Some("異常終了しました")
        );
        assert!(window.try_find("server-reconnect").is_none());
        assert!(
            window
                .try_find("stella/domes/aberration-error-stopped-l.svg")
                .is_some()
        );
    })
    .unwrap();
}

#[test]
fn empty_server_page_shows_the_registration_message() {
    let mut app = TestAppContext::single();
    app.update(init);
    let handle = app.open_window(size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), |window, cx| {
        let shell = cx.new(|_| Shell::new(AppState::empty(), || panic!("no server selected")));
        Root::new(shell, window, cx)
    });

    app.update_window(handle.into(), |_, window, cx| {
        window.click("menu-server", cx);
        assert_eq!(
            window.find("server-selection").value(),
            Some("登録されたサーバーはありません。")
        );
        assert!(window.try_find(("server-row", 1_u64)).is_none());
        assert!(window.try_find("log-tab").is_none());
    })
    .unwrap();
}

#[test]
fn copies_settings_without_rendering_the_password() {
    let mut app = TestAppContext::single();
    app.update(init);
    let handle = app.open_window(size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), |window, cx| {
        let shell = cx.new(|_| Shell::new(AppState::sample(), || mpsc::channel(1).1));
        Root::new(shell, window, cx)
    });

    app.update_window(handle.into(), |_, window, cx| {
        window.click("menu-server", cx);
        window.click("copy-session-name", cx);
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("島・はじまり")
        );

        assert_eq!(
            window.find("server-player-password").value(),
            Some("設定済み")
        );
        window.click("copy-player-password", cx);
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("stella-island-demo")
        );
        assert!(
            test_support::texts(window)
                .iter()
                .all(|text| !text.text().contains("stella-island-demo"))
        );

        window.click(("server-row", 4_u64), cx);
        assert_eq!(window.find("server-player-password").value(), Some("—"));
        assert_eq!(window.find("copy-player-password").disabled(), Some(true));
        window.click("copy-session-name", cx);
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("センター・建築用")
        );
    })
    .unwrap();
}

#[test]
fn filters_new_logs_and_copies_the_displayed_results() {
    let mut app = TestAppContext::single();
    app.update(init);
    let (sender, receiver) = mpsc::channel(2);
    let handle = app.open_window(size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), |window, cx| {
        let receiver = RefCell::new(Some(receiver));
        let shell = cx.new(|_| Shell::new(AppState::sample(), move || receiver.take().unwrap()));
        Root::new(shell, window, cx)
    });

    app.update_window(handle.into(), |_, window, cx| {
        window.click("menu-server", cx);
        assert_eq!(window.find("log-copy").disabled(), Some(true));
        assert!(window.find("log-list").bounds().size.height > px(180.));
        assert_eq!(window.find("rcon-tab").disabled(), Some(true));
        window.click("rcon-tab", cx);
        assert_eq!(window.find("log-tab").selected(), Some(true));
        assert_eq!(window.find("rcon-tab").selected(), Some(false));
    })
    .unwrap();

    sender
        .try_send(["初回バックアップ", "稼働中", "準備完了", "接続待ち"].map(str::to_owned))
        .unwrap();
    app.run_until_parked();
    app.update_window(handle.into(), |_, window, cx| {
        window.click("log-search", cx);
        window.input("バックアップ", cx);
        assert_eq!(
            window.find(("log-line", 0usize)).value(),
            Some("初回バックアップ")
        );
        assert!(window.try_find(("log-line", 1usize)).is_none());
    })
    .unwrap();

    sender
        .try_send(["次回バックアップ", "更新中", "更新完了", "再起動"].map(str::to_owned))
        .unwrap();
    app.run_until_parked();
    app.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(("log-line", 0usize)).value(), Some("次回バックアップ"));
        assert_eq!(window.find(("log-line", 1usize)).value(), Some("初回バックアップ"));
        assert!(window.try_find(("log-line", 2usize)).is_none());
        window.click("log-copy", cx);
        assert_eq!(cx.read_from_clipboard().unwrap().text().as_deref(), Some("次回バックアップ\n初回バックアップ"));

        window.click("clean", cx);
        assert_eq!(window.find(("log-line", 0usize)).value(), Some("再起動"));
        assert_eq!(window.find(("log-line", 7usize)).value(), Some("初回バックアップ"));
        window.click("log-copy", cx);
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("再起動\n更新完了\n更新中\n次回バックアップ\n接続待ち\n準備完了\n稼働中\n初回バックアップ"),
        );
    })
    .unwrap();
}
