use gpui_kit::{
    App, BorderStyle, ElementId, Entity, FocusHandle, Focusable as _, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window,
    base::Button,
    canvas,
    component::input::{Input, InputState},
    div, img,
    prelude::FluentBuilder as _,
    px, quad, rgb, svg, transparent_black,
};

use super::tokens::*;
use crate::ServerStatus;

#[derive(Clone, Copy)]
pub enum ButtonStyle {
    Primary,
    Standard,
    Danger,
}

#[derive(Clone, Copy)]
pub enum IconButtonStyle {
    Standard,
    Table,
    Primary,
    Danger,
}

#[derive(Clone, Copy)]
pub enum InputStyle {
    Normal,
    Search,
    Invalid,
    Disabled,
}

pub fn focus_ring(focus: FocusHandle) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            if focus.is_focused(window) {
                window.paint_quad(quad(
                    bounds.inset(-px(FOCUS_GAP + FOCUS_WIDTH)),
                    px(RADIUS),
                    transparent_black(),
                    px(FOCUS_WIDTH),
                    rgb(INK),
                    BorderStyle::Solid,
                ));
            }
        },
    )
    .absolute()
    .inset_0()
}

fn control(
    id: impl Into<ElementId>,
    disabled: bool,
    focus: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let id = id.into();
    let focus = focus.unwrap_or_else(|| {
        window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
    });
    Button::new(id)
        .relative()
        .rounded(px(RADIUS))
        .text_size(px(BODY_SIZE))
        .disabled(disabled)
        .track_focus(&focus)
        .when(!disabled, |button| {
            button.cursor_pointer().child(focus_ring(focus))
        })
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    style: ButtonStyle,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let label = label.into();
    text_button_surface(control(id, disabled, None, window, cx), style, disabled)
        .accessibility_label(label.clone())
        .child(label)
}

pub(super) fn focused_button(
    id: impl Into<ElementId>,
    label: SharedString,
    style: ButtonStyle,
    focus: FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    text_button_surface(control(id, false, Some(focus), window, cx), style, false)
        .accessibility_label(label.clone())
        .child(label)
}

fn text_button_surface(button: Button, style: ButtonStyle, disabled: bool) -> Button {
    let button = button
        .h(px(BUTTON_HEIGHT))
        .px(px(18.))
        .border_1()
        .whitespace_nowrap()
        .font_weight(FontWeight::SEMIBOLD);
    let button = match style {
        ButtonStyle::Primary => button
            .bg(rgb(INK))
            .border_color(rgb(INK))
            .text_color(rgb(PRIMARY_TEXT))
            .hover(|style| style.bg(rgb(PRIMARY_HOVER))),
        ButtonStyle::Standard => button
            .border_color(rgb(CONTROL))
            .text_color(rgb(INK))
            .hover(|style| style.bg(rgb(HOVER))),
        ButtonStyle::Danger => button
            .border_dashed()
            .border_color(rgb(INK))
            .text_color(rgb(INK))
            .hover(|style| style.bg(rgb(FIELD))),
    };
    button.when(disabled, |button| {
        button
            .bg(rgb(DISABLED))
            .border_color(rgb(CONTROL))
            .text_color(rgb(DISABLED_TEXT))
    })
}

pub fn icon_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_path: &'static str,
    style: IconButtonStyle,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let (button_size, icon_size) = match style {
        IconButtonStyle::Table => (TABLE_ICON_BUTTON_SIZE, TABLE_ICON_SIZE),
        _ => (ICON_BUTTON_SIZE, BUTTON_ICON_SIZE),
    };
    let primary = matches!(style, IconButtonStyle::Primary);
    control(id, disabled, None, window, cx)
        .size(px(button_size))
        .border_1()
        .border_color(rgb(CONTROL))
        .hover(|style| style.bg(rgb(HOVER)))
        .accessibility_label(label)
        .when(disabled, |button| button.bg(rgb(DISABLED)))
        .when(matches!(style, IconButtonStyle::Danger), |button| {
            button.border_dashed()
        })
        .when(primary, |button| {
            button
                .bg(rgb(if disabled { SUB } else { INK }))
                .hover(|style| style.bg(rgb(PRIMARY_HOVER)))
        })
        .child(svg().path(icon_path).size(px(icon_size)).text_color(rgb(
            match (primary, disabled) {
                (true, _) => PRIMARY_TEXT,
                (false, true) => DISABLED_TEXT,
                (false, false) => INK,
            },
        )))
}

fn status_parts(status: ServerStatus) -> (&'static str, &'static str, u32) {
    match status {
        ServerStatus::Running { .. } => ("stella/icons/status-running.svg", "起動中", RUNNING),
        ServerStatus::Stopped => ("stella/icons/status-stopped.svg", "停止中", SUB),
        ServerStatus::RunningError | ServerStatus::StoppedError => {
            ("stella/icons/status-error.svg", "エラー", ERROR)
        }
    }
}

pub fn status(status: ServerStatus) -> impl IntoElement {
    let (path, label, color) = status_parts(status);
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(BODY_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(color))
        .child(img(path).size(px(TABLE_ICON_SIZE)))
        .child(label)
}

pub fn underline_input(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    state: &Entity<InputState>,
    style: InputStyle,
    cx: &App,
) -> impl IntoElement {
    let disabled = matches!(style, InputStyle::Disabled);
    let line = match style {
        InputStyle::Normal | InputStyle::Search => CONTROL,
        InputStyle::Invalid => ERROR,
        InputStyle::Disabled => LINE,
    };
    div()
        .relative()
        .h(px(INPUT_HEIGHT))
        .when(matches!(style, InputStyle::Invalid), |frame| {
            frame.border_b_2()
        })
        .when(!matches!(style, InputStyle::Invalid), |frame| {
            frame.border_b_1()
        })
        .border_color(rgb(line))
        .when(disabled, |frame| frame.bg(rgb(DISABLED)))
        .child(
            Input::new(state)
                .id(id)
                .aria_label(label)
                .appearance(false)
                .cleanable(matches!(style, InputStyle::Search))
                .disabled(disabled)
                .rounded(px(RADIUS))
                .h_full()
                .px(px(8.))
                .text_size(px(BODY_SIZE))
                .text_color(rgb(if disabled { DISABLED_TEXT } else { INK })),
        )
        .when(!disabled, |frame| {
            frame.child(focus_ring(state.read(cx).focus_handle(cx)))
        })
}

pub fn tab_bar(id: impl Into<ElementId>) -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id(id)
        .role(Role::TabList)
        .flex()
        .gap(px(16.))
        .border_b_1()
        .border_color(rgb(LINE))
}

pub fn tab(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let label = label.into();
    control(id, disabled, None, window, cx)
        .role(Role::Tab)
        .aria_selected(selected)
        .accessibility_label(label.clone())
        .h(px(BUTTON_HEIGHT))
        .px(px(6.))
        .border_b_2()
        .border_color(if selected && !disabled {
            rgb(INK).into()
        } else {
            transparent_black()
        })
        .text_color(rgb(if selected && !disabled {
            INK
        } else if disabled {
            DISABLED_TEXT
        } else {
            SUB
        }))
        .when(selected, |button| button.font_weight(FontWeight::SEMIBOLD))
        .child(label)
}

pub fn left_list() -> gpui_kit::Div {
    div()
        .w(px(LIST_WIDTH))
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(1.))
}

pub fn list_row(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    server_status: ServerStatus,
    selected: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let label = label.into();
    let (path, status_label, _) = status_parts(server_status);
    control(id, false, None, window, cx)
        .accessibility_label(format!("{label}、{status_label}"))
        .aria_selected(selected)
        .w_full()
        .h(px(LIST_ROW_HEIGHT))
        .flex_none()
        .justify_start()
        .gap(px(7.))
        .px(px(12.))
        .border_l_2()
        .border_color(transparent_black())
        .hover(|style| style.bg(rgb(HOVER)))
        .when(selected, |button| {
            button
                .bg(rgb(FIELD))
                .border_color(rgb(INK))
                .font_weight(FontWeight::SEMIBOLD)
        })
        .child(img(path).size(px(TABLE_ICON_SIZE)))
        .child(label)
}

pub fn menu_item(
    id: impl Into<ElementId>,
    label: &'static str,
    selected: bool,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    control(id, disabled, None, window, cx)
        .accessibility_label(label)
        .aria_selected(selected)
        .justify_start()
        .w_full()
        .h(px(MENU_ROW_HEIGHT))
        .flex_none()
        .pl(px(12.))
        .gap(px(8.))
        .text_color(rgb(if selected { INK } else { SUB }))
        .when(disabled, |button| {
            button.text_color(rgb(DISABLED_TEXT)).opacity(0.65)
        })
        .when(selected, |button| button.font_weight(FontWeight::SEMIBOLD))
        .child(
            div()
                .size(px(5.))
                .when(selected, |marker| marker.bg(rgb(INK))),
        )
        .child(label)
}
