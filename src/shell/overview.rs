use gpui_kit::{
    Context, Div, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ObjectFit, ParentElement as _, Pixels, Role, StatefulInteractiveElement as _, Styled as _,
    StyledImage as _, Window,
    base::{Button, TestSupportExt as _, Toggle},
    component::label::Label,
    div, img, px, relative, rgb,
};
use stella::{
    AppState, Participation, Server, ServerStatus,
    overview::{Dome, SKY_HEIGHT, SKY_WIDTH, dome_layout},
    ui::{focus_ring, status, tokens::*},
};

use super::Shell;

const TABLE_HEIGHT: f32 = TABLE_HEADER_HEIGHT + 8. * OVERVIEW_ROW_HEIGHT;
const EMPTY_SKY_HEIGHT: f32 = 835.;
const MISSING: &str = "—";
const COLUMNS: [(&str, f32); 7] = [
    ("クラスター", 0.17),
    ("セッション名", 0.17),
    ("状態", 0.20),
    ("マップ", 0.15),
    ("参加人数", 0.10),
    ("バックアップ", 0.12),
    ("お気に入り", 0.09),
];

pub fn render(state: &AppState, window: &mut Window, cx: &mut Context<Shell>) -> impl IntoElement {
    let height = window.viewport_size().height - px(STATUS_BAR_HEIGHT);
    let sky = div().relative().flex_1().min_h_0().overflow_hidden();
    let page = div()
        .id("overview-page")
        .test_support()
        .h(height)
        .flex()
        .flex_col();
    if state.servers().is_empty() {
        return page.child(sky.child(empty_sky()));
    }

    let sky_height = height - px(TABLE_HEIGHT);
    page.child(
        sky.child(sky_background("stella/sky/overview.svg"))
            .children(
                dome_layout(state.servers())
                    .into_iter()
                    .map(|dome| dome_button(dome, sky_height, window, cx)),
            )
            .child(sky_action(
                "overview-add-server",
                "サーバーを追加",
                "stella/icons/plus.svg",
                1200.,
                452. / SKY_HEIGHT,
                34.,
            )),
    )
    .child(server_table(state, window, cx))
}

fn sky_background(path: &'static str) -> impl IntoElement {
    img(path)
        .absolute()
        .inset_0()
        .size_full()
        .object_fit(ObjectFit::Fill)
}

fn empty_sky() -> impl IntoElement {
    div()
        .size_full()
        .relative()
        .child(sky_background("stella/sky/overview-empty.svg"))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(relative(192. / EMPTY_SKY_HEIGHT))
                .flex()
                .justify_center()
                .child(
                    Label::new("サーバーはまだありません")
                        .id("overview-empty-message")
                        .text_size(px(TITLE_SIZE))
                        .font_weight(FontWeight::MEDIUM)
                        .bg(rgb(GROUND)),
                ),
        )
        .child(sky_action(
            "overview-import-server",
            "今あるサーバーを読み込む",
            "stella/icons/folder.svg",
            445.,
            375. / EMPTY_SKY_HEIGHT,
            84.,
        ))
        .child(sky_action(
            "overview-create-server",
            "新しくサーバーを作る",
            "stella/icons/plus.svg",
            845.,
            375. / EMPTY_SKY_HEIGHT,
            84.,
        ))
}

fn sky_action(
    id: &'static str,
    label: &'static str,
    icon: &'static str,
    x: f32,
    y: f32,
    radius: f32,
) -> impl IntoElement {
    let label_width = if radius > 34. { 240. } else { 150. };
    div()
        .absolute()
        .left(relative((x - label_width / 2.) / SKY_WIDTH))
        .top(relative(y))
        .w(relative(label_width / SKY_WIDTH))
        .child(
            Button::new(id)
                .absolute()
                .top(px(-radius))
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .disabled(true)
                .accessibility_label(label)
                .text_color(rgb(DISABLED_TEXT))
                .child(
                    div()
                        .size(px(2. * radius))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_dashed()
                        .border_color(rgb(CONTROL))
                        .bg(rgb(GROUND))
                        .child(img(icon).size(px(if radius > 34. { 32. } else { 20. }))),
                )
                .child(div().bg(rgb(GROUND)).child(label)),
        )
}

fn dome_button(
    dome: Dome<'_>,
    sky_height: Pixels,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> impl IntoElement + use<> {
    let Dome {
        server,
        seat,
        svg_path,
    } = dome;
    let id = server.id;
    let button_id = ("overview-dome", id.0);
    let focus = control_focus(button_id, window, cx);
    let r = seat.radius;
    let label_width = (2.10 * r).max(150.);
    let image_height = sky_height * (2.22 * r / SKY_HEIGHT);
    div()
        .absolute()
        .left(relative((seat.x - label_width / 2.) / SKY_WIDTH))
        .top(relative((seat.y - 1.17 * r) / SKY_HEIGHT))
        .w(relative(label_width / SKY_WIDTH))
        .child(
            Button::new(button_id)
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .line_height(px(17.))
                .cursor_pointer()
                .track_focus(&focus)
                .accessibility_label(server.session_name.clone())
                .on_click(cx.listener(move |shell, _, _, cx| shell.open_server(id, cx)))
                .child(focus_ring(focus))
                .child(
                    div()
                        .w_full()
                        .h(image_height)
                        .flex_none()
                        .relative()
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .w(relative(2.10 * r / label_width))
                                .rounded_full()
                                .bg(rgb(GROUND)),
                        )
                        .child(
                            img(svg_path)
                                .w(relative(2.10 * r / label_width))
                                .h_full()
                                .object_fit(ObjectFit::Fill),
                        ),
                )
                .child(
                    div()
                        .max_w_full()
                        .flex()
                        .flex_col()
                        .bg(rgb(GROUND))
                        .text_center()
                        .child(
                            div()
                                .text_ellipsis()
                                .text_size(px(DOME_LABEL_SIZE))
                                .font_weight(FontWeight::MEDIUM)
                                .child(server.session_name.clone()),
                        )
                        .child(
                            div()
                                .text_ellipsis()
                                .text_size(px(CAPTION_SIZE))
                                .text_color(rgb(SUB))
                                .child(server.map.name().to_owned()),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .gap(px(6.))
                                .child(status(server.status))
                                .children(match server.participation {
                                    Participation::Known { current, .. } => {
                                        Some(format!("{current}人"))
                                    }
                                    Participation::Unknown => Some("不明".to_owned()),
                                    Participation::Offline => None,
                                }),
                        ),
                ),
        )
}

fn server_table(
    state: &AppState,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> impl IntoElement {
    div()
        .id("overview-table")
        .role(Role::Table)
        .test_support()
        .h(px(TABLE_HEIGHT))
        .flex_none()
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(TABLE_HEADER_HEIGHT))
                .flex_none()
                .flex()
                .border_t_1()
                .border_b_1()
                .border_color(rgb(LINE))
                .text_size(px(CAPTION_SIZE))
                .text_color(rgb(SUB))
                .children(
                    COLUMNS
                        .iter()
                        .enumerate()
                        .map(|(column, (label, _))| cell(column).child(*label)),
                ),
        )
        .child(
            div()
                .id("overview-table-scroll")
                .test_support()
                .min_h_0()
                .flex_1()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .restrict_scroll_to_axis()
                .children(
                    state
                        .servers()
                        .iter()
                        .map(|server| server_row(server, window, cx)),
                ),
        )
}

fn server_row(
    server: &Server,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> impl IntoElement + use<> {
    let id = server.id;
    let session_id = ("overview-session", id.0);
    let session_focus = control_focus(session_id, window, cx);
    let favorite_id = ("overview-favorite", id.0);
    let favorite_focus = control_focus(favorite_id, window, cx);
    let players = match server.participation {
        Participation::Known { current, capacity } => format!("{current} / {capacity}"),
        Participation::Unknown => "不明".to_owned(),
        Participation::Offline => MISSING.to_owned(),
    };
    let favorite_icon = if server.favorite {
        "stella/icons/star-on.svg"
    } else {
        "stella/icons/star-off.svg"
    };
    let uptime = match server.status {
        ServerStatus::Running { uptime } => {
            let minutes = uptime.as_secs() / 60;
            let hours = minutes / 60;
            Some(if hours >= 24 {
                format!("{}日{}時間", hours / 24, hours % 24)
            } else if hours > 0 {
                format!("{hours}時間{}分", minutes % 60)
            } else {
                format!("{minutes}分")
            })
        }
        _ => None,
    };
    div()
        .id(("overview-row", id.0))
        .test_support()
        .w_full()
        .h(px(OVERVIEW_ROW_HEIGHT))
        .flex_none()
        .flex()
        .border_b_1()
        .border_color(rgb(LINE))
        .child(cell(0).child(server.cluster_name.as_deref().unwrap_or(MISSING).to_owned()))
        .child(
            cell(1).child(
                Button::new(session_id)
                    .relative()
                    .w_full()
                    .h(px(22.))
                    .justify_start()
                    .cursor_pointer()
                    .hover(|style| style.underline())
                    .accessibility_label(server.session_name.clone())
                    .track_focus(&session_focus)
                    .child(focus_ring(session_focus))
                    .child(div().text_ellipsis().child(server.session_name.clone()))
                    .on_click(cx.listener(move |shell, _, _, cx| shell.open_server(id, cx))),
            ),
        )
        .child(
            cell(2)
                .gap(px(8.))
                .child(status(server.status))
                .children(uptime.map(|duration| numeric().child(duration))),
        )
        .child(cell(3).child(server.map.name().to_owned()))
        .child(cell(4).child(numeric().child(players)))
        .child(
            cell(5).child(
                numeric().child(server.last_backup.as_deref().unwrap_or(MISSING).to_owned()),
            ),
        )
        .child(
            cell(6).child(
                Toggle::new(favorite_id)
                    .relative()
                    .pressed(server.favorite)
                    .accessibility_label(format!("{}のお気に入り", server.session_name))
                    .w(px(TABLE_ICON_BUTTON_SIZE))
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .track_focus(&favorite_focus)
                    .child(focus_ring(favorite_focus))
                    .child(img(favorite_icon).size(px(TABLE_ICON_SIZE)))
                    .on_change({
                        let toggle = cx.listener(move |shell, _, _, cx| {
                            if shell.state.toggle_favorite(id) {
                                cx.notify();
                            }
                        });
                        move |_, event, window, cx| toggle(event, window, cx)
                    }),
            ),
        )
}

fn cell(column: usize) -> Div {
    div()
        .w(relative(COLUMNS[column].1))
        .flex_none()
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .px(px(12.))
}

fn numeric() -> Div {
    div().font_family("Consolas").text_color(rgb(SUB))
}

fn control_focus(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> FocusHandle {
    window
        .use_keyed_state(id.into(), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}
