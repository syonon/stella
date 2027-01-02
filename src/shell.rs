mod overview;
mod server;
mod settings;

use gpui_kit::{
    AppContext as _, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Role, ScrollHandle, StatefulInteractiveElement as _, Styled as _, Window,
    base::{Scrollbar, ScrollbarMode, TestSupportExt as _},
    div, point,
    prelude::FluentBuilder as _,
    px, rgb,
};
use stella::{
    AppState, Page, ServerId,
    ui::{focus_ring, menu_item, tokens::*},
};

struct MenuItem {
    id: &'static str,
    label: &'static str,
    page: Option<Page>,
}

const MENU: [MenuItem; 6] = [
    MenuItem {
        id: "menu-overview",
        label: "概要",
        page: Some(Page::Overview),
    },
    MenuItem {
        id: "menu-clusters",
        label: "クラスター",
        page: None,
    },
    MenuItem {
        id: "menu-server",
        label: "サーバー",
        page: Some(Page::Server),
    },
    MenuItem {
        id: "menu-settings",
        label: "設定",
        page: Some(Page::Settings),
    },
    MenuItem {
        id: "menu-events-mods",
        label: "イベント・MOD",
        page: None,
    },
    MenuItem {
        id: "menu-backups",
        label: "バックアップ",
        page: None,
    },
];

const STELLA_SETTINGS: MenuItem = MenuItem {
    id: "menu-stella-settings",
    label: "Stellaの設定",
    page: None,
};

pub struct Shell {
    state: AppState,
    settings: settings::SettingsPage,
    main_scroll: ScrollHandle,
    log_panel: Option<(ServerId, gpui_kit::Entity<crate::log_panel::LogPanel>)>,
    open_logs: Box<dyn Fn() -> tokio::sync::mpsc::Receiver<crate::mock_logs::LogBatch>>,
}

impl Shell {
    pub fn new(
        state: AppState,
        open_logs: impl Fn() -> tokio::sync::mpsc::Receiver<crate::mock_logs::LogBatch> + 'static,
    ) -> Self {
        Self {
            state,
            settings: settings::SettingsPage::new(),
            main_scroll: ScrollHandle::new(),
            log_panel: None,
            open_logs: Box::new(open_logs),
        }
    }

    fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.state.page() != page {
            self.main_scroll.set_offset(point(px(0.), px(0.)));
        }
        self.state.navigate(page);
        cx.notify();
    }

    fn open_server(&mut self, id: ServerId, cx: &mut Context<Self>) {
        if self.state.select_server(id) {
            self.navigate(Page::Server, cx);
        }
    }

    fn scroll_main(
        &mut self,
        event: &gpui_kit::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let step = match event.keystroke.key.as_str() {
            "left" => px(48.),
            "right" => px(-48.),
            _ => return,
        };
        let mut offset = self.main_scroll.offset();
        offset.x = (offset.x + step).clamp(-self.main_scroll.max_offset().x, px(0.));
        self.main_scroll.set_offset(offset);
        window.refresh();
        cx.stop_propagation();
    }

    fn sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let active_page = self.state.page();
        let mut item = |item: &MenuItem| {
            menu_item(
                item.id,
                item.label,
                item.page == Some(active_page),
                item.page.is_none(),
                window,
                cx,
            )
            .when_some(item.page, |button, page| {
                button.on_click(cx.listener(move |shell, _, _, cx| {
                    shell.navigate(page, cx);
                }))
            })
        };
        let primary_items = MENU.iter().map(&mut item).collect::<Vec<_>>();
        div()
            .id("sidebar")
            .role(Role::Navigation)
            .w(px(SIDEBAR_WIDTH))
            .flex_none()
            .flex()
            .flex_col()
            .px(px(4.))
            .pt(px(18.))
            .pb(px(12.))
            .children(primary_items)
            .child(div().flex_1())
            .child(item(&STELLA_SETTINGS))
    }

    fn status_bar(&self) -> impl IntoElement {
        let total = self.state.servers().len();
        let running = self.state.running_count();
        let memory = self
            .state
            .memory_usage_percent()
            .map_or_else(|| "—".to_owned(), |percent| format!("{percent}%"));
        div()
            .id("status-bar")
            .role(Role::Status)
            .h(px(STATUS_BAR_HEIGHT))
            .flex_none()
            .flex()
            .items_center()
            .px(px(16.))
            .gap(px(20.))
            .border_t_1()
            .border_color(rgb(LINE))
            .text_size(px(CAPTION_SIZE))
            .text_color(rgb(SUB))
            .child("このPC")
            .when(total > 0, |bar| {
                bar.child(
                    gpui_kit::component::label::Label::new(format!(
                        "{total}台中{running}台が起動中"
                    ))
                    .id("status-server-count"),
                )
            })
            .child(format!("メモリ使用率 {memory}"))
            .when(self.state.page() == Page::Settings, |bar| {
                bar.when_some(self.settings.loaded_at.clone(), |bar, time| {
                    bar.child(div().flex_1()).child(
                        gpui_kit::component::label::Label::new(time).id("settings-loaded-at"),
                    )
                })
            })
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar = self.sidebar(window, cx);
        let page = self.state.page();
        if page == Page::Settings {
            self.settings.sync_inputs(&mut self.state, cx);
        }
        let list = match page {
            Page::Server => Some(server::list(&self.state, window, cx).into_any_element()),
            Page::Settings => {
                Some(settings::list(&self.settings, &self.state, window, cx).into_any_element())
            }
            Page::Overview => None,
        };
        let content = match page {
            Page::Overview => overview::render(&self.state, window, cx).into_any_element(),
            Page::Server => {
                if let Some(selected_id) = self.state.selected_server_id()
                    && !self
                        .log_panel
                        .as_ref()
                        .is_some_and(|(id, _)| *id == selected_id)
                {
                    let receiver = (self.open_logs)();
                    let panel = cx.new(|cx| crate::log_panel::LogPanel::new(window, cx, receiver));
                    self.log_panel = Some((selected_id, panel));
                }
                server::render(
                    &self.state,
                    self.log_panel.as_ref().map(|(_, panel)| panel.clone()),
                    window,
                    cx,
                )
                .into_any_element()
            }
            Page::Settings => self
                .settings
                .render(&self.state, window, cx)
                .into_any_element(),
        };
        let min_width = WINDOW_WIDTH
            - SIDEBAR_WIDTH
            - if list.is_some() {
                LIST_CONTENT_OFFSET
            } else {
                0.
            };
        let main_focus = window
            .use_keyed_state("main-scroll-focus", cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let can_scroll = window.viewport_size().width < px(WINDOW_WIDTH);
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(GROUND))
            .text_color(rgb(INK))
            .text_size(px(BODY_SIZE))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(sidebar)
                    .children(list)
                    .child(
                        div()
                            .relative()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .id("main-scroll")
                                    .role(Role::Main)
                                    .size_full()
                                    .overflow_scroll()
                                    .track_scroll(&self.main_scroll)
                                    .test_support()
                                    .when(can_scroll, |pane| {
                                        pane.track_focus(&main_focus)
                                            .on_key_down(cx.listener(Self::scroll_main))
                                    })
                                    .child(div().min_w(px(min_width)).min_h_full().child(content)),
                            )
                            .child(
                                Scrollbar::horizontal(&self.main_scroll)
                                    .mode(ScrollbarMode::Always),
                            )
                            .when(matches!(page, Page::Server | Page::Settings), |pane| {
                                pane.child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .left_0()
                                        .w(px(1.))
                                        .bg(rgb(LINE)),
                                )
                            })
                            .when(can_scroll, |pane| {
                                pane.child(
                                    div()
                                        .absolute()
                                        .inset(px(FOCUS_GAP + FOCUS_WIDTH + 1.))
                                        .child(focus_ring(main_focus)),
                                )
                            }),
                    ),
            )
            .child(self.status_bar())
            .children(self.settings.dialog(window, cx))
    }
}

fn title(id: &'static str, text: impl Into<gpui_kit::SharedString>) -> impl IntoElement {
    use gpui_kit::{FontWeight, component::label::Label};

    Label::new(text)
        .id(id)
        .text_size(px(TITLE_SIZE))
        .font_weight(FontWeight::MEDIUM)
}

fn selection(state: &AppState) -> impl IntoElement {
    use gpui_kit::component::label::Label;

    Label::new(state.selected_server().map_or_else(
        || "登録されたサーバーはありません。".to_owned(),
        |server| server.session_name.clone(),
    ))
    .id("server-selection")
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{ScrollDelta, TestAppContext, base::Root, init, size, test::TestWindowExt as _};

    fn shell(state: AppState) -> Shell {
        Shell::new(state, || tokio::sync::mpsc::channel(1).1)
    }

    #[test]
    fn empty_overview_has_disabled_registration_actions_and_no_table() {
        let mut app = TestAppContext::single();
        app.update(init);
        let handle = app.open_window(size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), |window, cx| {
            let shell = cx.new(|_| shell(AppState::empty()));
            Root::new(shell, window, cx)
        });

        app.update_window(handle.into(), |_, window, _| {
            assert_eq!(
                window.find("overview-empty-message").value(),
                Some("サーバーはまだありません")
            );
            assert_eq!(window.find("overview-import-server").disabled(), Some(true));
            assert_eq!(window.find("overview-create-server").disabled(), Some(true));
            assert!(window.try_find("overview-table").is_none());
            assert!(window.try_find("status-server-count").is_none());
        })
        .unwrap();
    }

    #[test]
    fn overview_favorites_move_domes_and_both_views_open_the_selected_server() {
        let mut app = TestAppContext::single();
        app.update(init);
        let handle = app.open_window(size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), |window, cx| {
            let shell = cx.new(|_| shell(AppState::sample()));
            Root::new(shell, window, cx)
        });

        app.update_window(handle.into(), |_, window, cx| {
            assert_eq!(window.find("overview-add-server").disabled(), Some(true));
            let first_row = window.find(("overview-row", 1_u64)).bounds();
            let last_row = window.find(("overview-row", 8_u64)).bounds();
            assert_eq!(first_row.size.height, px(OVERVIEW_ROW_HEIGHT));
            assert_eq!(last_row.origin.x, first_row.origin.x);
            assert_eq!(
                last_row.origin.y - first_row.origin.y,
                px(7. * OVERVIEW_ROW_HEIGHT)
            );
            let island_dome = ("overview-dome", 3_u64);
            let error_dome = ("overview-dome", 2_u64);
            let first_seat = window.find(island_dome).bounds();
            assert!(first_seat.size.height > px(100.));
            assert!(window.try_find(error_dome).is_none());

            window.click(("overview-favorite", 2_u64), cx);
            assert_ne!(window.find(island_dome).bounds(), first_seat);
            assert_eq!(
                window.find("status-server-count").value(),
                Some("8台中2台が起動中")
            );
            window.click(error_dome, cx);
            assert!(window.try_find("server-page").is_some());
            assert_eq!(
                window.find("server-selection").value(),
                Some("灼熱・乾燥地帯"),
            );

            window.click("menu-overview", cx);
            window.click(("overview-favorite", 2_u64), cx);
            assert!(window.try_find(error_dome).is_none());
            assert_eq!(window.find(island_dome).bounds(), first_seat);
            window.click(("overview-session", 4_u64), cx);
            assert!(window.try_find("server-page").is_some());
            assert_eq!(
                window.find("server-selection").value(),
                Some("センター・建築用")
            );
        })
        .unwrap();
    }

    #[test]
    fn sidebar_switches_three_pages_and_keeps_selection() {
        let mut app = TestAppContext::single();
        app.update(init);
        let handle = app.open_window(
            size(px(MIN_WINDOW_WIDTH), px(MIN_WINDOW_HEIGHT)),
            |window, cx| {
                let shell = cx.new(|_| shell(AppState::sample()));
                Root::new(shell, window, cx)
            },
        );

        app.update_window(handle.into(), |_, window, cx| {
            assert!(window.try_find("overview-page").is_some());
            window.click("menu-server", cx);
            assert!(window.try_find("server-page").is_some());
            window.click(("server-row", 4_u64), cx);
            assert_eq!(
                window.find("server-selection").value(),
                Some("センター・建築用")
            );
            window.click("menu-settings", cx);
            assert_eq!(window.find("settings-page").value(), Some("設定"));
            assert_eq!(
                window.find("server-selection").value(),
                Some("センター・建築用")
            );

            for id in [
                "menu-clusters",
                "menu-events-mods",
                "menu-backups",
                "menu-stella-settings",
            ] {
                assert_eq!(window.find(id).disabled(), Some(true));
                window.click(id, cx);
                assert_eq!(window.find("settings-page").value(), Some("設定"));
            }

            window.click("menu-overview", cx);
            assert!(window.try_find("overview-page").is_some());
            window.press("tab", cx);
            assert_eq!(window.find("menu-server").focused(), Some(true));
            window.press("enter", cx);
            assert_eq!(
                window.find("server-selection").value(),
                Some("センター・建築用")
            );

            let row = window.find(("server-row", 4_u64)).bounds();
            let page = window.find("server-page").bounds();
            assert_eq!(row.size, size(px(LIST_WIDTH), px(LIST_ROW_HEIGHT)));
            window.scroll(
                "server-page",
                ScrollDelta::Pixels(point(px(-120.), px(0.))),
                cx,
            );
            assert!(window.find("server-page").bounds().origin.x < page.origin.x);
            assert_eq!(window.find(("server-row", 4_u64)).bounds(), row);

            window.click(("server-row", 8_u64), cx);
            window.press("tab", cx);
            assert_eq!(window.find("main-scroll").focused(), Some(true));
            let scrolled = window.find("server-page").bounds();
            window.press("right", cx);
            assert!(window.find("server-page").bounds().origin.x < scrolled.origin.x);
            window.press("left", cx);
            assert_eq!(window.find("server-page").bounds(), scrolled);
        })
        .unwrap();
    }
}
