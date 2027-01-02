use std::rc::Rc;

use gpui_kit::{
    App, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Styled as _, Window,
    base::{Dialog, TestSupportExt as _},
    div, px, rgb, rgba,
};

use super::{
    controls::{ButtonStyle, focused_button},
    tokens::*,
};

#[derive(Clone, Copy)]
pub enum DialogWidth {
    Confirmation,
    DiffPreview,
}

pub struct ConfirmationLabels<'a> {
    pub title: &'a str,
    pub confirm: &'a str,
}

pub struct ConfirmationFocus {
    dialog: FocusHandle,
    cancel: FocusHandle,
    previous: Option<FocusHandle>,
}

impl ConfirmationFocus {
    pub fn open(window: &mut Window, cx: &mut App) -> Self {
        let focus = Self {
            dialog: cx.focus_handle(),
            cancel: cx.focus_handle().tab_stop(true),
            previous: window.focused(cx),
        };
        focus.cancel.focus(window, cx);
        focus
    }
}

pub fn confirmation_dialog(
    focus: &ConfirmationFocus,
    width: DialogWidth,
    labels: ConfirmationLabels<'_>,
    body: impl IntoElement,
    on_close: impl Fn(bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Dialog {
    let title = SharedString::from(labels.title.to_owned());
    let width = match width {
        DialogWidth::Confirmation => DIALOG_WIDTH,
        DialogWidth::DiffPreview => DIFF_DIALOG_WIDTH,
    };
    let previous = focus.previous.clone();
    let close = Rc::new(move |confirmed, window: &mut Window, cx: &mut App| {
        if let Some(previous) = &previous {
            previous.focus(window, cx);
        }
        on_close(confirmed, window, cx);
    });
    let cancel = focused_button(
        "dialog-cancel",
        "キャンセル".into(),
        ButtonStyle::Standard,
        focus.cancel.clone(),
        window,
        cx,
    )
    .on_click({
        let close = close.clone();
        move |_, window, cx| close(false, window, cx)
    });
    let confirm = super::button(
        "dialog-confirm",
        labels.confirm.to_owned(),
        ButtonStyle::Primary,
        false,
        window,
        cx,
    )
    .on_click({
        let close = close.clone();
        move |_, window, cx| close(true, window, cx)
    });
    Dialog::new(cx)
        .focus_handle(focus.dialog.clone())
        .accessibility_label(title.clone())
        .close_on_escape(false)
        .close_on_backdrop_press(false)
        .backdrop(div().absolute().inset_0().bg(rgba(OVERLAY)))
        .popup(
            div()
                .id("confirmation-frame")
                .test_support()
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                        cx.stop_propagation();
                        close(false, window, cx);
                    }
                })
                .w(px(width))
                .px(px(DIALOG_HORIZONTAL_PADDING))
                .pt(px(DIALOG_TOP_PADDING))
                .pb(px(DIALOG_BOTTOM_PADDING))
                .rounded(px(RADIUS))
                .border_1()
                .border_color(rgb(INK))
                .bg(rgb(FIELD))
                .text_color(rgb(INK))
                .text_size(px(BODY_SIZE))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .text_size(px(DIALOG_TITLE_SIZE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(body)
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(10.))
                        .child(cancel)
                        .child(confirm),
                ),
        )
}
