use gpui_kit::{
    AppContext as _, ClipboardItem, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, StatefulInteractiveElement as _, Styled as _, Subscription, Task,
    Window,
    base::TestSupportExt as _,
    component::{
        input::{InputEvent, InputState},
        label::Label,
    },
    div, px, rgb,
};
use stella::ui::{ButtonStyle, InputStyle, button, tab, tab_bar, tokens::*, underline_input};
use stella_core::recent_logs::RecentLogs;
use tokio::sync::mpsc;

use crate::mock_logs::LogBatch;

const RECEIVE_BATCH_LIMIT: usize = 4;

pub struct LogPanel {
    search: Entity<InputState>,
    logs: RecentLogs,
    _search_changes: Subscription,
    _receive_logs: Task<()>,
}

impl LogPanel {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        mut receiver: mpsc::Receiver<LogBatch>,
    ) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("ログを検索"));
        let search_changes = cx.subscribe(&search, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        let receive_logs = cx.spawn(async move |panel, cx| {
            let mut batches = Vec::with_capacity(RECEIVE_BATCH_LIMIT);
            while receiver.recv_many(&mut batches, RECEIVE_BATCH_LIMIT).await != 0 {
                if panel
                    .update(cx, |panel, cx| {
                        panel.logs.append(batches.drain(..).flatten());
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        });

        Self {
            search,
            logs: RecentLogs::default(),
            _search_changes: search_changes,
            _receive_logs: receive_logs,
        }
    }
}

impl gpui_kit::Render for LogPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search.read(cx).value();
        let mut matches = self.logs.matching(&query).peekable();
        let empty_message = matches.peek().is_none().then_some(if self.logs.is_empty() {
            "ログを待っています。"
        } else {
            "検索に一致するログがありません。"
        });
        let copy = button(
            "log-copy",
            "コピー",
            ButtonStyle::Standard,
            empty_message.is_some(),
            window,
            cx,
        )
        .on_click(cx.listener(|panel, _, _, cx| {
            let query = panel.search.read(cx).value();
            let text = panel.logs.matching(&query).collect::<Vec<_>>().join("\n");
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }));

        div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(6.))
            .pt(px(8.))
            .border_t_1()
            .border_color(rgb(LINE))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(20.))
                    .child(
                        tab_bar("server-log-tabs")
                            .mr_auto()
                            .child(tab("log-tab", "ログ", true, false, window, cx))
                            .child(tab("rcon-tab", "RCON", false, true, window, cx)),
                    )
                    .child(div().w(px(200.)).child(underline_input(
                        "log-search",
                        "ログを検索",
                        &self.search,
                        InputStyle::Search,
                        cx,
                    )))
                    .child(copy),
            )
            .child(
                div().relative().flex_1().min_h(px(180.)).child(
                    div()
                        .id("log-list")
                        .test_support()
                        .role(Role::TabPanel)
                        .absolute()
                        .inset_0()
                        .overflow_scroll()
                        .py(px(8.))
                        .px(px(14.))
                        .bg(rgb(FIELD))
                        .font_family("Consolas")
                        .text_size(px(CAPTION_SIZE))
                        .line_height(px(LOG_LINE_HEIGHT))
                        .whitespace_nowrap()
                        .children(matches.enumerate().map(|(index, line)| {
                            Label::new(line.to_owned())
                                .id(("log-line", index))
                                .h(px(LOG_LINE_HEIGHT))
                        }))
                        .children(empty_message.map(Label::new)),
                ),
            )
    }
}
