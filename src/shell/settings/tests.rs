use gpui_kit::{
    App, AppContext as _, TestAppContext, Window, base::Root, init, px, size,
    test::TestWindowExt as _,
};
use stella::AppState;

use super::{DIFF_DIALOG_WIDTH, Shell, WINDOW_HEIGHT, WINDOW_WIDTH};

fn with_settings(test: impl FnOnce(&mut Window, &mut App)) {
    let mut app = TestAppContext::single();
    app.update(init);
    let handle = app.open_window(size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), |window, cx| {
        let shell = cx.new(|_| Shell::new(AppState::sample(), || tokio::sync::mpsc::channel(1).1));
        Root::new(shell, window, cx)
    });
    app.update_window(handle.into(), |_, window, cx| {
        window.click("menu-settings", cx);
        test(window, cx);
    })
    .unwrap();
}

fn replace(window: &mut Window, cx: &mut App, field: &'static str, value: &str) {
    window.click(field, cx);
    window.press(
        if cfg!(target_os = "macos") {
            "cmd-a"
        } else {
            "ctrl-a"
        },
        cx,
    );
    window.input(value, cx);
    assert_eq!(window.find(field).value(), Some(value), "replace {field}");
}

fn assert_input_locked(window: &mut Window, cx: &mut App, field: &'static str) {
    let before = window.find(field).value().map(str::to_owned);
    window.click(field, cx);
    assert_eq!(window.find(field).focused(), Some(false), "{field}");
    window.input("x", cx);
    assert_eq!(window.find(field).value(), before.as_deref(), "{field}");
}

#[test]
fn only_stopped_servers_can_edit_discard_and_save() {
    with_settings(|window, cx| {
        assert!(
            window
                .find("settings-loaded-at")
                .value()
                .is_some_and(|text| text.ends_with(" に読み込み"))
        );

        for id in [1_u64, 2, 3] {
            window.click(("settings-server", id), cx);
            for field in ["SessionName", "Port"] {
                assert_input_locked(window, cx, field);
            }
            for button in ["settings-discard", "settings-save"] {
                assert_eq!(window.find(button).disabled(), Some(true), "{button}");
            }
        }

        window.click(("settings-server", 5_u64), cx);
        window.click("settings-rates", cx);
        assert_input_locked(window, cx, "HarvestAmountMultiplier");
        assert_eq!(
            window
                .find("settings-reset-HarvestAmountMultiplier")
                .disabled(),
            Some(true)
        );
        window.click("settings-basic", cx);

        window.click(("settings-server", 4_u64), cx);
        replace(window, cx, "Port", "0");
        assert_eq!(window.find("settings-save").disabled(), Some(true));
        assert_eq!(window.find("settings-discard").disabled(), Some(true));
        replace(window, cx, "Port", "7788");
        assert_ne!(window.find("settings-discard").disabled(), Some(true));
        window.click("settings-discard", cx);
        assert_eq!(window.find("Port").value(), Some("7778"));

        replace(window, cx, "SessionName", "センター・更新");
        window.click("settings-save", cx);
        assert_eq!(
            window.find("confirmation-frame").bounds().size.width,
            px(DIFF_DIALOG_WIDTH)
        );
        assert_eq!(window.find("dialog-cancel").focused(), Some(true));
        window.press("enter", cx);
        assert!(window.try_find("dialog-confirm").is_none());
        assert_ne!(window.find("settings-save").disabled(), Some(true));

        window.click("settings-save", cx);
        window.click("dialog-confirm", cx);
        assert_eq!(window.find("settings-save").disabled(), Some(true));
        assert_eq!(
            window.find("server-selection").value(),
            Some("センター・更新")
        );
        assert_eq!(window.find("SessionName").value(), Some("センター・更新"));
    });
}

#[test]
fn common_save_applies_to_checked_servers_and_keeps_global_selection() {
    with_settings(|window, cx| {
        const RATE: &str = "XPMultiplier";
        window.click(("settings-server", 4_u64), cx);
        window.click("settings-rates", cx);
        replace(window, cx, RATE, "3.0");
        window.click("settings-save", cx);
        window.click("dialog-confirm", cx);

        window.click("settings-common", cx);
        assert!(window.try_find("settings-basic").is_none());
        assert_eq!(window.find("settings-world").disabled(), Some(true));
        replace(window, cx, "settings-search", "経験値");
        assert!(window.try_find("HarvestAmountMultiplier").is_none());
        replace(window, cx, RATE, "2.0");
        window.click("settings-save", cx);

        assert_eq!(
            window.find(("settings-apply", 3_u64)).disabled(),
            Some(true)
        );
        assert_eq!(
            window.find(("settings-apply", 4_u64)).checked(),
            Some(false)
        );
        assert_eq!(window.find(("settings-apply", 6_u64)).checked(), Some(true));
        assert_eq!(window.find(("settings-apply", 7_u64)).checked(), Some(true));
        window.click(("settings-apply", 6_u64), cx);
        window.click("dialog-confirm", cx);
        assert_eq!(window.find(RATE).value(), Some("2.0"));
        assert_eq!(window.find("settings-save").disabled(), Some(true));

        window.click("menu-overview", cx);
        window.click("menu-server", cx);
        assert_eq!(
            window.find("server-selection").value(),
            Some("センター・建築用")
        );
        window.click("menu-settings", cx);
        for (id, value) in [(4_u64, "3.0"), (6, "1.0"), (7, "2.0"), (3, "1.0")] {
            window.click(("settings-server", id), cx);
            assert_eq!(window.find(RATE).value(), Some(value));
        }
        window.click(("settings-server", 4_u64), cx);
        let reset = "settings-reset-XPMultiplier";
        assert_ne!(window.find(reset).disabled(), Some(true));
        window.click(reset, cx);
        assert_eq!(window.find(RATE).value(), Some("2.0"));
        assert_ne!(window.find("settings-save").disabled(), Some(true));

        window.click(("settings-server", 6_u64), cx);
        replace(window, cx, RATE, "1");
        window.input(".5", cx);
        assert_eq!(window.find(RATE).value(), Some("1.5"));
        assert_ne!(window.find("settings-save").disabled(), Some(true));
    });
}

#[test]
fn empty_state_opens_common_rates_settings() {
    let mut app = TestAppContext::single();
    app.update(init);
    let handle = app.open_window(size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), |window, cx| {
        let shell = cx.new(|_| Shell::new(AppState::empty(), || tokio::sync::mpsc::channel(1).1));
        Root::new(shell, window, cx)
    });
    app.update_window(handle.into(), |_, window, cx| {
        window.click("menu-settings", cx);
        assert!(window.try_find("settings-basic").is_none());
        assert_eq!(window.find("XPMultiplier").value(), Some("1.0"));
        assert_eq!(window.find("settings-save").disabled(), Some(true));
        replace(window, cx, "XPMultiplier", "2.5");
        assert_ne!(window.find("settings-save").disabled(), Some(true));
    })
    .unwrap();
}
