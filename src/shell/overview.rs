use gpui_kit::{IntoElement, ParentElement as _, Styled as _, div, px, rgb};
use stella::{AppState, ui::tokens::*};

pub fn render(state: &AppState) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .p(px(30.))
        .child(super::title("overview-page", "概要"))
        .child(
            div()
                .text_color(rgb(SUB))
                .child(format!("登録したサーバー {} 台", state.servers().len())),
        )
}
