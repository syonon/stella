use gpui_kit::{
    ClipboardItem, Context, ElementId, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    base::{Button, TestSupportExt as _},
    component::{input::InputState, label::Label, tooltip::Tooltip},
    div, img,
    prelude::FluentBuilder as _,
    px, rgb,
};
use stella::{
    AppState, Participation, Server, ServerStatus,
    overview::dome_svg_path,
    ui::{
        ButtonStyle, IconButtonStyle, InputStyle, button, icon_button, left_list, list_row, status,
        tokens::*, underline_input,
    },
};

use super::Shell;
use crate::log_panel::LogPanel;

const MISSING: &str = "—";
const SUMMARY_WIDTH: f32 = 250.;
const MIN_DETAIL_HEIGHT: f32 = 700.;

pub fn list(state: &AppState, window: &mut Window, cx: &mut Context<Shell>) -> impl IntoElement {
    let rows = state.servers().iter().map(|server| {
        let id = server.id;
        list_row(
            ("server-row", id.0),
            server.session_name.clone(),
            server.status,
            state.selected_server_id() == Some(id),
            window,
            cx,
        )
        .on_click(cx.listener(move |shell, _, _, cx| {
            if shell.state.select_server(id) {
                cx.notify();
            }
        }))
    });
    div()
        .flex_none()
        .w(px(LIST_CONTENT_OFFSET))
        .pl(px(LIST_CONTENT_OFFSET - LIST_WIDTH))
        .pt(px(30.))
        .child(left_list().children(rows))
}

pub fn render(
    state: &AppState,
    logs: Option<Entity<LogPanel>>,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> impl IntoElement {
    let page = div()
        .id("server-page")
        .test_support()
        .h((window.viewport_size().height - px(STATUS_BAR_HEIGHT)).max(px(MIN_DETAIL_HEIGHT)))
        .flex()
        .flex_col()
        .gap(px(20.))
        .pl(px(DETAIL_CONTENT_OFFSET - LIST_CONTENT_OFFSET))
        .pt(px(30.))
        .pr(px(CONTENT_RIGHT_PADDING))
        .pb(px(20.));
    let Some(server) = state.selected_server() else {
        return page
            .child(super::title("server-title", "サーバー"))
            .child(super::selection(state));
    };

    page.child(header(server, window, cx))
        .child(
            div()
                .flex()
                .flex_none()
                .gap(px(25.))
                .child(summary(server, window, cx))
                .child(resources(server))
                .child(settings(server, window, cx)),
        )
        .children(logs)
}

fn header(server: &Server, window: &mut Window, cx: &mut Context<Shell>) -> impl IntoElement {
    let mut header = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(16.))
        .child(super::title(
            "server-selection",
            server.session_name.clone(),
        ))
        .child(status(server.status));
    match server.status {
        ServerStatus::Running { uptime } => {
            let hours = uptime.as_secs() / 3600;
            let text = if hours >= 24 {
                format!("{}日{}時間", hours / 24, hours % 24)
            } else if hours > 0 {
                format!("{hours}時間{}分", uptime.as_secs() / 60 % 60)
            } else {
                format!("{}分", uptime.as_secs() / 60)
            };
            header = header.child(Label::new(text).id("server-uptime").text_color(rgb(SUB)));
        }
        ServerStatus::RunningError => {
            header = header
                .child(Label::new("RCONに接続できません").id("server-error-reason"))
                .child(button(
                    "server-reconnect",
                    "RCONに再接続",
                    ButtonStyle::Standard,
                    true,
                    window,
                    cx,
                ));
        }
        ServerStatus::StoppedError => {
            header = header.child(Label::new("異常終了しました").id("server-error-reason"));
        }
        ServerStatus::Stopped => {}
    }
    header
}

fn summary(server: &Server, window: &mut Window, cx: &mut Context<Shell>) -> impl IntoElement {
    let radius = 84.;
    let path = SharedString::from(dome_svg_path(server, radius));
    let running = matches!(server.status, ServerStatus::Running { .. });
    let stopped = matches!(
        server.status,
        ServerStatus::Stopped | ServerStatus::StoppedError
    );
    let stop_label = if server.status == ServerStatus::RunningError {
        "強制停止"
    } else {
        "停止"
    };
    let operations = [
        (
            "server-start",
            "起動",
            "stella/icons/start.svg",
            if stopped {
                IconButtonStyle::Primary
            } else {
                IconButtonStyle::Standard
            },
        ),
        (
            "server-restart",
            "再起動",
            "stella/icons/restart.svg",
            IconButtonStyle::Danger,
        ),
        (
            "server-stop",
            stop_label,
            "stella/icons/stop.svg",
            IconButtonStyle::Danger,
        ),
        (
            "server-save",
            "保存",
            "stella/icons/save.svg",
            IconButtonStyle::Standard,
        ),
        (
            "server-update",
            "アップデート",
            "stella/icons/update.svg",
            if running {
                IconButtonStyle::Danger
            } else {
                IconButtonStyle::Standard
            },
        ),
    ];
    let participation = match server.participation {
        Participation::Known { current, capacity } => format!("{current} / {capacity}"),
        Participation::Unknown => "不明".to_owned(),
        Participation::Offline => MISSING.to_owned(),
    };

    div()
        .w(px(SUMMARY_WIDTH))
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(img(path.clone()).id(path).test_support().size(px(180.)))
        .child(
            div()
                .child(summary_row("参加人数", participation))
                .child(summary_row(
                    "最終保存",
                    server.last_save.as_deref().unwrap_or(MISSING).to_owned(),
                ))
                .child(summary_row(
                    "バックアップ",
                    server.last_backup.as_deref().unwrap_or(MISSING).to_owned(),
                )),
        )
        .child(
            div()
                .flex()
                .gap(px(10.))
                .children(operations.into_iter().map(|(id, label, path, style)| {
                    let button = icon_button(id, label, path, style, true, window, cx);
                    div()
                        .id((ElementId::from("operation-hint"), id))
                        .tooltip(move |window, cx| Tooltip::new(label).build(window, cx))
                        .child(button)
                })),
        )
}

fn summary_row(label: &'static str, value: String) -> impl IntoElement {
    div()
        .flex()
        .h(px(26.))
        .items_center()
        .child(div().w(px(104.)).text_color(rgb(SUB)).child(label))
        .child(value)
}

fn resources(server: &Server) -> impl IntoElement {
    let memory = match server.status {
        ServerStatus::Running { .. } | ServerStatus::RunningError => server.memory_gb,
        ServerStatus::Stopped | ServerStatus::StoppedError => None,
    };
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(metric("server-memory", "メモリ使用量", memory))
        .child(metric(
            "server-folder-size",
            "フォルダーの容量",
            server.folder_gb,
        ))
}

fn metric(id: &'static str, label: &'static str, gigabytes: Option<f32>) -> impl IntoElement {
    let value = gigabytes.map_or_else(|| MISSING.to_owned(), |size| format!("{size:.1} GB"));
    div()
        .flex()
        .items_center()
        .justify_between()
        .border_t_1()
        .border_color(rgb(LINE))
        .pt(px(10.))
        .child(Label::new(label).font_weight(FontWeight::SEMIBOLD))
        .child(Label::new(value).id(id).text_size(px(METRIC_SIZE)))
}

fn settings(server: &Server, window: &mut Window, cx: &mut Context<Shell>) -> impl IntoElement {
    let password = server
        .settings
        .player_password
        .as_deref()
        .filter(|value| !value.is_empty());
    let announcement = window.use_keyed_state("server-announcement", cx, |window, cx| {
        InputState::new(window, cx).placeholder("参加中のプレイヤーに送る内容")
    });
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            section("サーバー設定")
                .child(
                    setting_row("セッション名", Label::new(server.session_name.clone())).child(
                        copy_button(
                            "copy-session-name",
                            "セッション名をコピー",
                            Some(&server.session_name),
                            window,
                            cx,
                        ),
                    ),
                )
                .child(
                    setting_row(
                        "参加パスワード",
                        Label::new(if password.is_some() {
                            "設定済み"
                        } else {
                            MISSING
                        })
                        .id("server-player-password"),
                    )
                    .child(copy_button(
                        "copy-player-password",
                        "参加パスワードをコピー",
                        password,
                        window,
                        cx,
                    )),
                )
                .child(setting_row(
                    "マップ",
                    Label::new(server.map.name().to_owned()),
                ))
                .child(setting_row(
                    "最大人数",
                    Label::new(server.settings.max_players.to_string()),
                ))
                .child(setting_row(
                    "ゲームポート",
                    Label::new(server.settings.game_port.to_string()),
                ))
                .child(setting_row(
                    "RCONポート",
                    Label::new(server.settings.rcon_port.to_string()),
                ))
                .child(
                    setting_row(
                        "場所",
                        Label::new(server.location.to_string_lossy().into_owned()).truncate(),
                    )
                    .child(icon_button(
                        "server-open-folder",
                        "フォルダーを開く",
                        "stella/icons/folder.svg",
                        IconButtonStyle::Table,
                        true,
                        window,
                        cx,
                    )),
                ),
        )
        .child(
            section("アナウンス").child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(div().flex_1().min_w_0().child(underline_input(
                        "server-announcement-input",
                        "アナウンスの内容",
                        &announcement,
                        InputStyle::Disabled,
                        cx,
                    )))
                    .child(icon_button(
                        "server-send-announcement",
                        "参加中の全員に送信",
                        "stella/icons/send.svg",
                        IconButtonStyle::Standard,
                        true,
                        window,
                        cx,
                    )),
            ),
        )
}

fn section(title: &'static str) -> gpui_kit::Div {
    div()
        .flex()
        .flex_col()
        .border_t_1()
        .border_color(rgb(LINE))
        .pt(px(10.))
        .child(
            Label::new(title)
                .mb(px(6.))
                .font_weight(FontWeight::SEMIBOLD),
        )
}

fn setting_row(label: &'static str, value: Label) -> gpui_kit::Div {
    div()
        .flex()
        .items_center()
        .h(px(29.))
        .gap(px(12.))
        .child(
            div()
                .w(px(106.))
                .flex_none()
                .text_color(rgb(SUB))
                .child(label),
        )
        .child(div().min_w_0().child(value))
}

fn copy_button(
    id: &'static str,
    label: &'static str,
    value: Option<&str>,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> Button {
    let button = icon_button(
        id,
        label,
        "stella/icons/copy.svg",
        IconButtonStyle::Table,
        value.is_none(),
        window,
        cx,
    );
    button.when_some(value.map(str::to_owned), |button, value| {
        button.on_click(move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
        })
    })
}
#[cfg(test)]
mod tests;
