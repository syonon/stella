#[cfg(test)]
mod log_panel;
mod mock_logs;
mod shell;

use gpui_kit::{
    AppContext as _, Bounds, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions,
    application,
    component::{Theme, ThemeMode},
    init, open_window, px, size,
};
use serde::Deserialize;
use shell::Shell;
use stella::{AppState, assets::StellaAssets, ui::tokens::*};

#[derive(Deserialize)]
struct SettingsDictionary {
    session_name: String,
    game_port: String,
}

fn smoke_test() -> gpui_kit::Result<()> {
    let dictionary: SettingsDictionary =
        serde_json::from_str(include_str!("../assets/settings-ja.json"))?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_time()
        .build()?;
    let (sender, mut receiver) = tokio::sync::mpsc::channel(1);
    runtime.spawn(mock_logs::produce_mock_logs(
        sender,
        mock_logs::LOG_BATCH_INTERVAL,
    ));
    let batch = receiver
        .blocking_recv()
        .ok_or_else(|| std::io::Error::other("Log producer stopped before the first batch"))?;
    let SettingsDictionary {
        session_name,
        game_port,
    } = dictionary;
    if session_name.is_empty() || game_port.is_empty() {
        return Err(std::io::Error::other("Setting names are missing from the dictionary").into());
    }
    println!("{session_name}: {}", batch[0]);
    Ok(())
}

fn main() -> gpui_kit::Result<()> {
    let argument = std::env::args_os().nth(1);
    if argument.as_deref().is_some_and(|arg| arg == "--smoke-test") {
        return smoke_test();
    }
    let state = if argument.as_deref().is_some_and(|arg| arg == "--empty") {
        AppState::empty()
    } else {
        AppState::sample()
    };

    application().with_assets(StellaAssets).run(move |cx| {
        init(cx);
        Theme::change(ThemeMode::Light, None, cx);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)),
                cx,
            ))),
            window_min_size: Some(size(px(MIN_WINDOW_WIDTH), px(MIN_WINDOW_HEIGHT))),
            titlebar: Some(TitlebarOptions {
                title: Some("Stella".into()),
                appears_transparent: false,
                ..Default::default()
            }),
            ..Default::default()
        };
        open_window(options, cx, move |_, cx| cx.new(|_| Shell::new(state))).detach_and_log_err(cx);
    });
    Ok(())
}
