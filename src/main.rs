mod log_panel;
mod mock_logs;
mod shell;

use gpui_kit::{
    AppContext as _, Bounds, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions,
    application,
    component::{Theme, ThemeMode},
    init, open_window, px, size,
};
use shell::Shell;
use stella::{
    AppState,
    assets::StellaAssets,
    settings::{SettingKey, SettingsDictionary},
    ui::tokens::*,
};

fn smoke_test() -> gpui_kit::Result<()> {
    let dictionary = SettingsDictionary::load()?;
    let session_name = dictionary
        .settings()
        .iter()
        .find(|setting| setting.key == SettingKey::SessionName)
        .ok_or_else(|| std::io::Error::other("SessionName is missing from the dictionary"))?;
    let runtime = mock_logs::runtime()?;
    let mut receiver = mock_logs::subscribe(runtime.handle());
    let batch = receiver
        .blocking_recv()
        .ok_or_else(|| std::io::Error::other("Log producer stopped before the first batch"))?;
    println!("{}: {}", session_name.name, batch[0]);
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
    let runtime = mock_logs::runtime()?;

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
        open_window(options, cx, move |_, cx| {
            cx.new(|_| Shell::new(state, move || mock_logs::subscribe(runtime.handle())))
        })
        .detach_and_log_err(cx);
    });
    Ok(())
}
