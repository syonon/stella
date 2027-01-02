use gpui_kit::{Context, IntoElement, ParentElement as _, Styled as _, Window, div, px};
use stella::{
    AppState,
    ui::{left_list, list_row, status, tokens::*},
};

use super::Shell;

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

pub fn render(state: &AppState) -> impl IntoElement {
    div()
        .min_h_full()
        .flex()
        .flex_col()
        .gap(px(14.))
        .pl(px(DETAIL_CONTENT_OFFSET - LIST_CONTENT_OFFSET))
        .pt(px(30.))
        .pr(px(CONTENT_RIGHT_PADDING))
        .child(super::title("server-page", "サーバー"))
        .child(super::selection(state))
        .children(state.selected_server().map(|server| {
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .child(server.map.name().to_owned())
                .child(status(server.status))
        }))
}
