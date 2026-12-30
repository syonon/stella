use gpui_kit::component::{
    ActiveTheme as _,
    button::{Button, ButtonVariants as _},
    form::{Field, Form},
    input::{Input, InputState},
    label::Label,
};
use gpui_kit::{
    AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TaskExt as _, TitlebarOptions, Window, WindowBounds, WindowOptions, application,
    assets::Assets, div, init, open_window, px, size,
};
use stella::{ServerSettings, SettingsError};

const SESSION_NAME: &str = "セッション名";
const GAME_PORT: &str = "ゲームポート";

struct SettingsForm {
    session_name: Entity<InputState>,
    game_port: Entity<InputState>,
    saved: Option<ServerSettings>,
    error: Option<SettingsError>,
}

impl SettingsForm {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let session_name = cx.new(|cx| InputState::new(window, cx).placeholder("例：夜の島"));
        let game_port = cx.new(|cx| InputState::new(window, cx).default_value("7777"));

        Self {
            session_name,
            game_port,
            saved: None,
            error: None,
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
}

impl Render for SettingsForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let saved = self.saved.as_ref().map_or_else(
            || "まだ保存されていません。".to_owned(),
            |settings| format!("{}（ポート {}）", settings.session_name, settings.game_port),
        );
        let error = self.error.as_ref().map(|error| match error {
            SettingsError::EmptySessionName => "セッション名を入力してください。",
            SettingsError::InvalidGamePort => "ゲームポートに 1～65535 の整数を入力してください。",
        });
        let theme = cx.theme();

        div()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .w_full()
                    .max_w(px(560.))
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(Label::new("サーバー設定").text_2xl())
                    .child(
                        Label::new(
                            "試作フォームです。保存した値はこの画面を閉じるまで保持します。",
                        )
                        .text_color(theme.muted_foreground),
                    )
                    .child(
                        Form::vertical()
                            .child(
                                Field::new().label(SESSION_NAME).child(
                                    Input::new(&self.session_name)
                                        .id("session-name")
                                        .aria_label(SESSION_NAME),
                                ),
                            )
                            .child(
                                Field::new()
                                    .label(GAME_PORT)
                                    .child(Input::new(&self.game_port).aria_label(GAME_PORT)),
                            )
                            .footer(
                                Button::new("save")
                                    .primary()
                                    .label("保存")
                                    .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
                            ),
                    )
                    .children(error.map(|message| Label::new(message).text_color(theme.danger)))
                    .child(
                        div()
                            .p_3()
                            .rounded_md()
                            .bg(theme.muted)
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(Label::new("最後に保存した設定"))
                            .child(Label::new(saved).id("saved-settings")),
                    ),
            )
    }
}

fn main() {
    application().with_assets(Assets).run(|cx| {
        init(cx);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(560.), px(450.)),
                cx,
            ))),
            window_min_size: Some(size(px(360.), px(440.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Stella ‧ サーバー設定".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        open_window(options, cx, |window, cx| {
            cx.new(|cx| SettingsForm::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{ClipboardItem, TestAppContext, base::Root, test::TestWindowExt as _};

    #[test]
    fn enter_in_the_input_leaves_saving_to_the_save_button() {
        let mut app = TestAppContext::single();
        app.update(init);
        let handle = app.open_window(size(px(560.), px(450.)), |window, cx| {
            let form = cx.new(|cx| SettingsForm::new(window, cx));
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
