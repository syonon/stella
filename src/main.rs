mod log_panel;
mod mock_logs;
mod prototype_assets;

use std::path::PathBuf;

use gpui_kit::component::{
    ActiveTheme as _,
    button::{Button, ButtonVariants as _},
    form::{Field, Form},
    input::{Input, InputState},
    label::Label,
};
use gpui_kit::{
    AppContext as _, Bounds, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, PathPromptOptions, Render, StatefulInteractiveElement as _, Styled as _,
    TaskExt as _, TitlebarOptions, Window, WindowBounds, WindowOptions, application,
    assets::IconName, div, img, init, open_window, px, size,
};
use log_panel::LogPanel;
use mock_logs::{LOG_BATCH_INTERVAL, LogBatch, produce_mock_logs};
use prototype_assets::{ISLAND_DOME, PrototypeAssets, SettingsDictionary};
use stella_core::{ServerSettings, SettingsError};
use tokio::sync::mpsc;

const LOG_CHANNEL_CAPACITY: usize = 16;

struct SettingsForm {
    session_name: Entity<InputState>,
    game_port: Entity<InputState>,
    saved: Option<ServerSettings>,
    error: Option<SettingsError>,
    dictionary: SettingsDictionary,
    folder: Option<PathBuf>,
    logs: Entity<LogPanel>,
}

impl SettingsForm {
    fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        dictionary: SettingsDictionary,
        receiver: mpsc::Receiver<LogBatch>,
    ) -> Self {
        let session_name = cx.new(|cx| InputState::new(window, cx).placeholder("例：夜の島"));
        let game_port = cx.new(|cx| InputState::new(window, cx).default_value("7777"));

        Self {
            session_name,
            game_port,
            saved: None,
            error: None,
            dictionary,
            folder: None,
            logs: cx.new(|cx| LogPanel::new(window, cx, receiver)),
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let session_name = self.session_name.read(cx).value();
        let game_port = self.game_port.read(cx).value();

        match ServerSettings::from_input(&session_name, &game_port) {
            Ok(settings) => {
                self.saved = Some(settings);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }

    fn choose_folder(&mut self, cx: &mut Context<Self>) {
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("フォルダーを選択".into()),
        });
        cx.spawn(async move |form, cx| -> gpui_kit::Result<()> {
            if let Some(folder) = selection.await??.and_then(|paths| paths.into_iter().next()) {
                form.update(cx, |form, cx| {
                    form.folder = Some(folder);
                    cx.notify();
                })?;
            }
            Ok(())
        })
        .detach_and_log_err(cx);
    }
}

impl Render for SettingsForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let saved = self.saved.as_ref().map_or_else(
            || "まだ保存されていません。".to_owned(),
            |settings| {
                format!(
                    "{}（ポート {}）",
                    settings.session_name(),
                    settings.game_port()
                )
            },
        );
        let error = self.error.as_ref().map(|error| match error {
            SettingsError::EmptySessionName => "セッション名を入力してください。",
            SettingsError::InvalidGamePort => "ゲームポートに 1～65535 の整数を入力してください。",
        });
        let theme = cx.theme();

        let folder = self.folder.as_ref().map_or_else(
            || "フォルダーは未選択です。".to_owned(),
            |path| path.display().to_string(),
        );
        let session_name = &self.dictionary.session_name;
        let game_port = &self.dictionary.game_port;

        div()
            .id("server-settings")
            .size_full()
            .overflow_y_scroll()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .w_full()
                    .p_6()
                    .flex()
                    .items_start()
                    .gap_6()
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(Label::new("サーバー設定").text_2xl())
                            .child(
                                Form::vertical()
                                    .child(
                                        Field::new().label(session_name.clone()).child(
                                            Input::new(&self.session_name)
                                                .id("session-name")
                                                .aria_label(session_name.clone()),
                                        ),
                                    )
                                    .child(Field::new().label(game_port.clone()).child(
                                        Input::new(&self.game_port).aria_label(game_port.clone()),
                                    ))
                                    .footer(
                                        Button::new("save")
                                            .primary()
                                            .label("保存")
                                            .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
                                    ),
                            )
                            .children(
                                error.map(|message| Label::new(message).text_color(theme.danger)),
                            )
                            .child(
                                div()
                                    .p_3()
                                    .rounded_md()
                                    .bg(theme.muted)
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(Label::new("最後に保存した設定"))
                                    .child(Label::new(saved).id("saved-settings"))
                                    .child(
                                        Label::new("保存内容は画面を閉じるまで保持します。")
                                            .text_color(theme.muted_foreground),
                                    ),
                            )
                            .child(
                                div()
                                    .child(
                                        Button::new("choose-folder")
                                            .icon(IconName::FolderOpen)
                                            .label("フォルダーを選択")
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.choose_folder(cx)
                                                }),
                                            ),
                                    )
                                    .child(Label::new(folder).id("selected-folder")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(img(ISLAND_DOME).w(px(84.)).h(px(89.)))
                                    .child(Label::new("アイランド・停止中")),
                            ),
                    )
                    .child(div().min_w_0().flex_1().child(self.logs.clone())),
            )
    }
}

fn main() -> gpui_kit::Result<()> {
    let dictionary = SettingsDictionary::load()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_time()
        .build()?;
    let (sender, mut receiver) = mpsc::channel(LOG_CHANNEL_CAPACITY);
    runtime.spawn(produce_mock_logs(sender, LOG_BATCH_INTERVAL));

    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--smoke-test")
    {
        let batch = receiver
            .blocking_recv()
            .ok_or_else(|| std::io::Error::other("Log producer stopped before the first batch"))?;
        println!("{}: {}", dictionary.session_name, batch[0]);
        return Ok(());
    }

    application().with_assets(PrototypeAssets).run(move |cx| {
        init(cx);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(860.), px(570.)),
                cx,
            ))),
            window_min_size: Some(size(px(600.), px(400.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Stella ‧ サーバー設定".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        open_window(options, cx, move |window, cx| {
            cx.new(|cx| SettingsForm::new(window, cx, dictionary, receiver))
        })
        .detach_and_log_err(cx);
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{ClipboardItem, TestAppContext, base::Root, test::TestWindowExt as _};

    #[test]
    fn enter_in_the_input_leaves_saving_to_the_save_button() {
        let mut app = TestAppContext::single();
        app.update(init);
        let dictionary = SettingsDictionary::load().unwrap();
        let (_sender, receiver) = mpsc::channel(1);
        let handle = app.open_window(size(px(860.), px(570.)), move |window, cx| {
            let form = cx.new(|cx| SettingsForm::new(window, cx, dictionary, receiver));
            Root::new(form, window, cx)
        });

        app.update_window(handle.into(), |_, window, cx| {
            window.click("session-name", cx);
            cx.write_to_clipboard(ClipboardItem::new_string("夜の島".into()));
            window.press("ctrl-v", cx);
            assert_eq!(window.find("session-name").value(), Some("夜の島"));

            window.press("enter", cx);
            assert_eq!(
                window.find("saved-settings").value(),
                Some("まだ保存されていません。")
            );

            window.click("save", cx);
            assert_eq!(
                window.find("saved-settings").value(),
                Some("夜の島（ポート 7777）")
            );
        })
        .unwrap();
    }
}
