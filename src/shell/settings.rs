use std::collections::HashMap;

use gpui_kit::{
    AppContext as _, Context, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription,
    Window,
    component::{
        Disableable as _,
        checkbox::Checkbox,
        input::{InputEvent, InputState},
        label::Label,
    },
    div, img,
    prelude::FluentBuilder as _,
    px, rgb,
};
use stella::{
    AppState,
    settings::{
        PreviewSelection, SettingDefinition, SettingGroup, SettingKey, SettingsDictionary,
        SettingsSavePlan, SettingsTarget,
    },
    ui::{
        ButtonStyle, ConfirmationFocus, ConfirmationLabels, DialogWidth, InputStyle, button,
        confirmation_dialog, left_list, list_row, menu_item, tab, tab_bar, tokens::*,
        underline_input,
    },
};

use super::Shell;

#[cfg(test)]
mod tests;

const TABS: [(&str, &str, Option<SettingGroup>); 6] = [
    ("settings-basic", "基本", Some(SettingGroup::Basic)),
    ("settings-rates", "倍率", Some(SettingGroup::Rates)),
    ("settings-access", "参加制限", None),
    ("settings-world", "ワールド", None),
    ("settings-launch", "起動引数", None),
    ("settings-ini", "元のINI", None),
];
const NAME_WIDTH: f32 = 168.;
const KEY_WIDTH: f32 = 240.;
const COMMON_WIDTH: f32 = 208.;
const DEFAULT_WIDTH: f32 = 78.;

struct SettingInput {
    state: Entity<InputState>,
    synced: SharedString,
    _subscription: Subscription,
}

pub(super) struct SettingsPage {
    dictionary: Result<SettingsDictionary, toml::de::Error>,
    viewing_common: bool,
    group: SettingGroup,
    search: Option<(Entity<InputState>, Subscription)>,
    input_target: Option<SettingsTarget>,
    inputs: HashMap<SettingKey, SettingInput>,
    preview: Option<(ConfirmationFocus, SettingsSavePlan)>,
    pub(super) loaded_at: Option<String>,
}

impl SettingsPage {
    pub(super) fn new() -> Self {
        let dictionary = SettingsDictionary::load();
        let loaded_at = dictionary.is_ok().then(|| {
            let now = jiff::ZonedDateTime::now();
            format!(
                "{:02}:{:02}:{:02} に読み込み",
                now.hour(),
                now.minute(),
                now.second()
            )
        });
        Self {
            dictionary,
            viewing_common: false,
            group: SettingGroup::Basic,
            search: None,
            input_target: None,
            inputs: HashMap::new(),
            preview: None,
            loaded_at,
        }
    }

    fn target(&self, state: &AppState) -> SettingsTarget {
        match (self.viewing_common, state.selected_server_id()) {
            (false, Some(id)) => SettingsTarget::Server(id),
            _ => SettingsTarget::Common,
        }
    }

    pub(super) fn sync_inputs(&mut self, state: &mut AppState, cx: &Context<Shell>) {
        let (Ok(dictionary), Some(target)) = (&self.dictionary, self.input_target) else {
            return;
        };
        for (key, input) in &mut self.inputs {
            let current = input.state.read(cx).value();
            if current == input.synced {
                continue;
            }
            if let Some(definition) = dictionary
                .settings()
                .iter()
                .find(|definition| definition.key == *key)
            {
                state.set_setting(target, definition, current.to_string());
            }
            input.synced = current;
        }
    }

    pub(super) fn render(
        &mut self,
        state: &AppState,
        window: &mut Window,
        cx: &mut Context<Shell>,
    ) -> impl IntoElement + use<> {
        let target = self.target(state);
        let common = target == SettingsTarget::Common;
        let page = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .pl(px(DETAIL_CONTENT_OFFSET - LIST_CONTENT_OFFSET))
            .pt(px(30.))
            .pr(px(CONTENT_RIGHT_PADDING))
            .pb(px(20.))
            .child(super::title("settings-page", "設定"))
            .when(common, |page| page.child("共通設定"))
            .when(!common, |page| page.child(super::selection(state)));
        let Ok(dictionary) = &self.dictionary else {
            return page.child("設定辞書を読み込めませんでした。");
        };

        let group = if common {
            SettingGroup::Rates
        } else {
            self.group
        };
        if self.input_target != Some(target) {
            self.inputs.clear();
            self.input_target = Some(target);
        }
        let (search, _) = self.search.get_or_insert_with(|| {
            let search =
                cx.new(|cx| InputState::new(window, cx).placeholder("日本語名かキー名で検索"));
            let subscription = cx.subscribe(&search, |_, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            });
            (search, subscription)
        });
        let query = search.read(cx).value();
        let toolbar = div()
            .flex()
            .justify_between()
            .gap(px(12.))
            .child(tab_bar("settings-tabs").children(TABS.iter().filter_map(
                |&(id, label, tab_group)| {
                    if common && tab_group == Some(SettingGroup::Basic) {
                        return None;
                    }
                    Some(
                        tab(
                            id,
                            label,
                            tab_group == Some(group),
                            tab_group.is_none(),
                            window,
                            cx,
                        )
                        .when_some(tab_group, |tab, group| {
                            tab.on_click(cx.listener(move |shell, _, _, cx| {
                                shell.settings.group = group;
                                cx.notify();
                            }))
                        }),
                    )
                },
            )))
            .child(div().w(px(220.)).flex_none().child(underline_input(
                "settings-search",
                "設定を検索",
                search,
                InputStyle::Search,
                cx,
            )));
        let server_rates = !common && group == SettingGroup::Rates;
        let header = table_line()
            .h(px(TABLE_HEADER_HEIGHT))
            .text_color(rgb(SUB))
            .text_size(px(CAPTION_SIZE))
            .child(div().w(px(NAME_WIDTH)).flex_none().child("項目"))
            .child(div().w(px(KEY_WIDTH)).flex_none().child("キー"))
            .child(div().flex_1().child("設定値"))
            .when(server_rates, |row| {
                row.child(div().w(px(COMMON_WIDTH)).flex_none().child("共通設定"))
            })
            .when(group == SettingGroup::Rates, |row| {
                row.child(
                    div()
                        .w(px(DEFAULT_WIDTH))
                        .flex_none()
                        .text_right()
                        .child("デフォルト"),
                )
            });
        let rows = dictionary
            .settings()
            .iter()
            .filter(|definition| definition.group == group && definition.matches(query.as_ref()))
            .map(|definition| {
                let value = state.setting_value(target, definition).unwrap_or_default();
                let input = self
                    .inputs
                    .entry(definition.key)
                    .or_insert_with(|| setting_input(definition, &value, window, cx));
                setting_row(state, target, definition, &input.state, window, cx)
            })
            .collect::<Vec<_>>();
        let can_save = state.can_save_settings(target);
        page.child(toolbar)
            .child(header)
            .child(div().flex().flex_col().children(rows))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(16.))
                    .child(
                        button(
                            "settings-discard",
                            "変更を破棄",
                            ButtonStyle::Standard,
                            !can_save,
                            window,
                            cx,
                        )
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            if shell.state.discard_settings(target) {
                                shell.settings.inputs.clear();
                                cx.notify();
                            }
                        })),
                    )
                    .child(
                        button(
                            "settings-save",
                            "保存",
                            ButtonStyle::Primary,
                            !can_save,
                            window,
                            cx,
                        )
                        .on_click(cx.listener(
                            move |shell, _, window, cx| {
                                if let Ok(dictionary) = &shell.settings.dictionary
                                    && let Some(plan) =
                                        shell.state.plan_settings_save(target, dictionary)
                                {
                                    shell.settings.preview =
                                        Some((ConfirmationFocus::open(window, cx), plan));
                                    cx.notify();
                                }
                            },
                        )),
                    ),
            )
    }

    pub(super) fn dialog(
        &self,
        window: &mut Window,
        cx: &mut Context<Shell>,
    ) -> Option<gpui_kit::base::Dialog> {
        let (focus, plan) = self.preview.as_ref()?;
        let body = div()
            .id("settings-preview-body")
            .max_h(window.viewport_size().height - px(180.))
            .overflow_y_scroll()
            .pr(px(12.))
            .children(plan.targets().iter().map(|target| {
                let label = match target.selection {
                    PreviewSelection::Required => {
                        div().child(target.name.clone()).into_any_element()
                    }
                    selection => {
                        let SettingsTarget::Server(id) = target.target else {
                            return div().into_any_element();
                        };
                        Checkbox::new(("settings-apply", id.0))
                            .checked(selection == PreviewSelection::Selected)
                            .disabled(selection == PreviewSelection::Unavailable)
                            .label(target.name.clone())
                            .on_change({
                                let update = cx.entity().downgrade();
                                move |checked, _, cx| {
                                    let _updated = update.update(cx, |shell, cx| {
                                        if let Some((_, plan)) = &mut shell.settings.preview
                                            && plan.set_selected(id, *checked)
                                        {
                                            cx.notify();
                                        }
                                    });
                                }
                            })
                            .into_any_element()
                    }
                };
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .py(px(8.))
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(label))
                    .when(target.changes.is_empty(), |section| {
                        section.child(
                            div()
                                .text_size(px(CAPTION_SIZE))
                                .text_color(rgb(SUB))
                                .child("変更なし"),
                        )
                    })
                    .children(target.changes.iter().map(|change| {
                        div()
                            .flex()
                            .gap(px(8.))
                            .items_start()
                            .child(
                                div()
                                    .w(px(144.))
                                    .flex_none()
                                    .text_size(px(CAPTION_SIZE))
                                    .text_color(rgb(SUB))
                                    .child(change.destination.label()),
                            )
                            .child(div().w(px(144.)).flex_none().child(change.name.clone()))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(format!("{} → {}", change.before, change.after)),
                            )
                    }))
                    .into_any_element()
            }));
        let close = cx.entity().downgrade();
        Some(confirmation_dialog(
            focus,
            DialogWidth::DiffPreview,
            ConfirmationLabels {
                title: "保存する変更の確認",
                confirm: "保存する",
            },
            body,
            move |confirmed, _, cx| {
                let _updated = close.update(cx, |shell, cx| {
                    if let Some((_, plan)) = shell.settings.preview.take()
                        && confirmed
                        && shell.state.save_settings(plan)
                    {
                        shell.settings.inputs.clear();
                    }
                    cx.notify();
                });
            },
            window,
            cx,
        ))
    }
}

pub(super) fn list(
    settings: &SettingsPage,
    state: &AppState,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> impl IntoElement + use<> {
    let target = settings.target(state);
    let mut common = menu_item(
        "settings-common",
        "共通設定",
        target == SettingsTarget::Common,
        false,
        window,
        cx,
    )
    .on_click(cx.listener(|shell, _, _, cx| {
        shell.settings.viewing_common = true;
        cx.notify();
    }));
    if state.settings_dirty(SettingsTarget::Common) {
        common = common.child("*");
    }
    let rows = state.servers().iter().map(|server| {
        let id = server.id;
        let server_target = SettingsTarget::Server(id);
        list_row(
            ("settings-server", id.0),
            server.session_name.clone(),
            server.status,
            target == server_target,
            window,
            cx,
        )
        .when(state.settings_differs(id), |row| row.child(differs_icon()))
        .when(state.settings_dirty(server_target), |row| row.child("*"))
        .on_click(cx.listener(move |shell, _, _, cx| {
            if shell.state.select_server(id) {
                shell.settings.viewing_common = false;
                cx.notify();
            }
        }))
    });
    div()
        .flex_none()
        .w(px(LIST_CONTENT_OFFSET))
        .pl(px(LIST_CONTENT_OFFSET - LIST_WIDTH))
        .pt(px(30.))
        .child(
            left_list()
                .child(common)
                .child(div().my(px(6.)).border_b_1().border_color(rgb(LINE)))
                .children(rows),
        )
}

fn setting_input(
    definition: &SettingDefinition,
    value: &str,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> SettingInput {
    let state = cx.new(|cx| {
        InputState::new(window, cx)
            .masked(definition.is_password())
            .default_value(value.to_owned())
    });
    let subscription = cx.subscribe(&state, |_, _, event, cx| {
        if matches!(event, InputEvent::Change) {
            cx.notify();
        }
    });
    SettingInput {
        state,
        synced: value.to_owned().into(),
        _subscription: subscription,
    }
}

fn table_line() -> gpui_kit::Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(8.))
        .border_b_1()
        .border_color(rgb(LINE))
}

fn differs_icon() -> impl IntoElement {
    img("stella/icons/differs.svg")
        .size(px(TABLE_ICON_SIZE))
        .flex_none()
}

fn setting_row(
    state: &AppState,
    target: SettingsTarget,
    definition: &SettingDefinition,
    input: &Entity<InputState>,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> impl IntoElement + use<> {
    let key = definition.key;
    let editable = state.settings_editable(target);
    let error = definition.validate(input.read(cx).value().as_ref()).err();
    let style = if !editable {
        InputStyle::Disabled
    } else if error.is_some() {
        InputStyle::Invalid
    } else {
        InputStyle::Normal
    };
    let mut row = table_line()
        .min_h(px(TABLE_ROW_HEIGHT))
        .py(px(4.))
        .when(state.setting_changed(target, definition), |row| {
            row.bg(rgb(FIELD)).font_weight(FontWeight::SEMIBOLD)
        })
        .child(
            div()
                .w(px(NAME_WIDTH))
                .flex_none()
                .child(definition.name.clone()),
        )
        .child(
            div()
                .w(px(KEY_WIDTH))
                .flex_none()
                .text_color(rgb(SUB))
                .text_size(px(CAPTION_SIZE))
                .child(key.as_str()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(underline_input(
                    key.as_str(),
                    definition.name.clone(),
                    input,
                    style,
                    cx,
                ))
                .when_some(error.filter(|_| editable), |field, message| {
                    field.child(
                        Label::new(message)
                            .text_size(px(CAPTION_SIZE))
                            .text_color(rgb(ERROR)),
                    )
                }),
        );
    if let SettingsTarget::Server(id) = target
        && definition.group == SettingGroup::Rates
    {
        let mut common = div()
            .w(px(COMMON_WIDTH))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(px(CAPTION_SIZE))
            .text_color(rgb(SUB));
        if state.setting_differs_from_common(id, definition) {
            common = common
                .child(differs_icon())
                .child(
                    state
                        .saved_setting_value(SettingsTarget::Common, definition)
                        .unwrap_or_default(),
                )
                .child(
                    button(
                        format!("settings-reset-{}", key.as_str()),
                        "共通に戻す",
                        ButtonStyle::Standard,
                        !editable,
                        window,
                        cx,
                    )
                    .on_click(cx.listener(move |shell, _, window, cx| {
                        if let Ok(dictionary) = &shell.settings.dictionary
                            && let Some(definition) = dictionary
                                .settings()
                                .iter()
                                .find(|definition| definition.key == key)
                            && shell.state.reset_setting_to_common(id, definition)
                        {
                            if let Some(value) = shell
                                .state
                                .setting_value(SettingsTarget::Server(id), definition)
                                && let Some(input) = shell.settings.inputs.get_mut(&key)
                            {
                                input.synced = value.clone().into();
                                input
                                    .state
                                    .update(cx, |input, cx| input.set_value(value, window, cx));
                            }
                            cx.notify();
                        }
                    })),
                );
        } else {
            common = common.child("同じ");
        }
        row = row.child(common);
    }
    row.when_some(definition.default.clone(), |row, value| {
        row.child(
            div()
                .w(px(DEFAULT_WIDTH))
                .flex_none()
                .text_right()
                .text_size(px(CAPTION_SIZE))
                .text_color(rgb(SUB))
                .child(value),
        )
    })
}
