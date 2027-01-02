use gpui_kit::{
    AppContext as _, BorderStyle, Context, Entity, IntoElement, ParentElement as _, Render,
    Styled as _, TestAppContext, Window, base::Root, component::input::InputState, div, init, px,
    rgb, size, test::TestWindowExt as _,
};

use super::*;

struct Controls {
    input: Entity<InputState>,
    disabled_input: Entity<InputState>,
    dialog: Option<ConfirmationFocus>,
    confirmed: bool,
}

impl Render for Controls {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let danger = button("danger", "停止", ButtonStyle::Danger, false, window, cx).on_click(
            cx.listener(|this, _, window, cx| {
                this.dialog = Some(ConfirmationFocus::open(window, cx));
                cx.notify();
            }),
        );
        let disabled = icon_button(
            "disabled-icon",
            "削除",
            "stella/icons/delete.svg",
            IconButtonStyle::Standard,
            true,
            window,
            cx,
        );
        let tab = tab("disabled-tab", "ログ", false, true, window, cx);
        let dialog = self.dialog.as_ref().map(|focus| {
            let close = cx.entity().downgrade();
            confirmation_dialog(
                focus,
                DialogWidth::Confirmation,
                ConfirmationLabels {
                    title: "サーバーを停止しますか？",
                    confirm: "停止",
                },
                div().child("ワールドを保存してから停止します。"),
                move |confirmed, _, cx| {
                    let _updated = close.update(cx, |this, cx| {
                        this.dialog = None;
                        this.confirmed = confirmed;
                        cx.notify();
                    });
                },
                window,
                cx,
            )
        });
        div()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(danger)
            .child(disabled)
            .child(tab_bar("tabs").child(tab))
            .child(underline_input(
                "input",
                "セッション名",
                &self.input,
                InputStyle::Invalid,
                cx,
            ))
            .child(underline_input(
                "disabled-input",
                "ポート",
                &self.disabled_input,
                InputStyle::Disabled,
                cx,
            ))
            .children(dialog)
    }
}

#[test]
fn tab_skips_disabled_parts_and_cancel_receives_initial_dialog_focus() {
    let mut app = TestAppContext::single();
    app.update(init);
    let mut controls = None;
    let handle = app.open_window(size(px(760.), px(480.)), |window, cx| {
        let view = cx.new(|cx| Controls {
            input: cx.new(|cx| InputState::new(window, cx)),
            disabled_input: cx.new(|cx| InputState::new(window, cx)),
            dialog: None,
            confirmed: false,
        });
        controls = Some(view.clone());
        Root::new(view, window, cx)
    });
    let controls = controls.unwrap();

    app.update_window(handle.into(), |_, window, cx| {
        window.click("danger", cx);
        assert_eq!(window.find("dialog-cancel").focused(), Some(true));
        assert_eq!(window.find("dialog-confirm").focused(), Some(false));
        window.press("enter", cx);
        assert!(window.try_find("dialog-cancel").is_none());
        assert!(!controls.read(cx).confirmed);
        assert_eq!(window.find("danger").focused(), Some(true));
        let button = window.find("danger").bounds();
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        assert!(quads.iter().any(|quad| {
            quad.border_style == BorderStyle::Dashed && quad.border_color == rgb(tokens::INK).into()
        }));
        assert!(quads.iter().any(|quad| {
            quad.border_style == BorderStyle::Solid
                && quad.border_color == rgb(tokens::INK).into()
                && quad.content_mask.bounds.size.height.0 == tokens::FOCUS_WIDTH * scale
                && quad.content_mask.bounds.bottom().0 < f32::from(button.origin.y) * scale
                && quad.bounds.size.width.0 > f32::from(button.size.width) * scale
        }));

        window.press("tab", cx);
        assert_eq!(window.find("input").focused(), Some(true));
        assert_eq!(window.find("disabled-icon").disabled(), Some(true));
        assert_eq!(window.find("disabled-tab").disabled(), Some(true));
        window.press("tab", cx);
        assert_eq!(window.find("danger").focused(), Some(true));

        window.press("space", cx);
        assert_eq!(window.find("dialog-cancel").focused(), Some(true));
        window.press("tab", cx);
        assert_eq!(window.find("dialog-confirm").focused(), Some(true));
        window.press("tab", cx);
        assert_eq!(window.find("dialog-cancel").focused(), Some(true));
        window.press("shift-tab", cx);
        window.press("enter", cx);
        assert!(controls.read(cx).confirmed);

        window.press("enter", cx);
        window.press("escape", cx);
        assert!(window.try_find("dialog-cancel").is_none());
        assert!(!controls.read(cx).confirmed);
    })
    .unwrap();
}
