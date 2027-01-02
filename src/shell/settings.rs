use gpui_kit::{IntoElement, ParentElement as _, Styled as _, div, px};
use stella::AppState;

pub fn render(state: &AppState) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .p(px(30.))
        .child(super::title("settings-page", "設定"))
        .child(super::selection(state))
}
