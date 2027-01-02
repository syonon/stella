mod overview;
mod server;
mod settings;

use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, Window,
    base::{Scrollbar, ScrollbarMode, TestSupportExt as _},
    div, point,
    prelude::FluentBuilder as _,
    px, rgb,
};
use stella::{
    AppState, Page,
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
    main_scroll: ScrollHandle,
}

impl Shell {
    pub fn new(state: AppState) -> Self {
        Self {
            state,
            main_scroll: ScrollHandle::new(),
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
                    if shell.state.page() != page {
                        shell.main_scroll.set_offset(point(px(0.), px(0.)));
                    }
                    shell.state.navigate(page);
                    cx.notify();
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
            .child(format!("{total}台中{running}台が起動中"))
            .child(format!("メモリ使用率 {memory}"))
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar = self.sidebar(window, cx);
        let page = self.state.page();
        let list = (page == Page::Server)
            .then(|| server::list(&self.state, window, cx).into_any_element());
        let content = match page {
            Page::Overview => overview::render(&self.state).into_any_element(),
            Page::Server => server::render(&self.state).into_any_element(),
            Page::Settings => settings::render(&self.state).into_any_element(),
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
                            .when(page == Page::Server, |pane| {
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
    }
}

fn title(id: &'static str, text: &'static str) -> impl IntoElement {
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
    use gpui_kit::{
        AppContext as _, ScrollDelta, TestAppContext, base::Root, init, size,
        test::TestWindowExt as _,
    };

    #[test]
    fn sidebar_switches_three_pages_and_keeps_selection() {
        let mut app = TestAppContext::single();
        app.update(init);
        let handle = app.open_window(
            size(px(MIN_WINDOW_WIDTH), px(MIN_WINDOW_HEIGHT)),
            |window, cx| {
                let shell = cx.new(|_| Shell::new(AppState::sample()));
                Root::new(shell, window, cx)
            },
        );

        app.update_window(handle.into(), |_, window, cx| {
            assert_eq!(window.find("overview-page").value(), Some("概要"));
            window.click("menu-server", cx);
            assert_eq!(window.find("server-page").value(), Some("サーバー"));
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
            assert_eq!(window.find("overview-page").value(), Some("概要"));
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
