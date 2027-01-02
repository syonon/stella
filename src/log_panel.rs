use gpui_kit::component::{
    ActiveTheme as _,
    input::{Input, InputEvent, InputState},
    label::Label,
};
use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, StatefulInteractiveElement as _, Styled as _, Subscription, Task, Window, div, px,
};
use stella_core::recent_logs::{RETAINED_LOG_LINES, RecentLogs};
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
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("例：バックアップ"));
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

impl Render for LogPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search.read(cx).value();
        let mut matches = self.logs.matching(&query).peekable();
        let empty_message = matches.peek().is_none().then_some(if self.logs.is_empty() {
            "ログを待っています。"
        } else {
            "検索に一致するログがありません。"
        });
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Label::new("模擬ログ").text_2xl())
            .child(
                Input::new(&self.search)
                    .id("log-search")
                    .aria_label("ログを検索")
                    .cleanable(true),
            )
            .child(
                Label::new(format!(
                    "保持中のログ {} / {RETAINED_LOG_LINES} 行",
                    self.logs.len()
                ))
                .id("retained-logs")
                .text_color(theme.muted_foreground),
            )
            .child(
                div()
                    .id("log-list")
                    .h(px(320.))
                    .overflow_y_scroll()
                    .rounded_md()
                    .p_3()
                    .bg(theme.muted)
                    .children(
                        matches.enumerate().map(|(index, line)| {
                            Label::new(line.to_owned()).id(("log-line", index))
                        }),
                    )
                    .children(empty_message.map(Label::new)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{
        ClipboardItem, TestAppContext, base::Root, init, size, test::TestWindowExt as _,
    };

    #[test]
    fn active_search_updates_when_logs_arrive_and_clearing_shows_all_rows() {
        let mut app = TestAppContext::single();
        app.update(init);
        let (sender, receiver) = mpsc::channel(2);
        let handle = app.open_window(size(px(440.), px(520.)), |window, cx| {
            let panel = cx.new(|cx| LogPanel::new(window, cx, receiver));
            Root::new(panel, window, cx)
        });

        sender
            .try_send(["初回バックアップ", "稼働中", "準備完了", "接続待ち"].map(str::to_owned))
            .unwrap();
        app.run_until_parked();
        app.update_window(handle.into(), |_, window, cx| {
            window.click("log-search", cx);
            cx.write_to_clipboard(ClipboardItem::new_string("バックアップ".into()));
            window.press("ctrl-v", cx);

            assert_eq!(
                window.find(("log-line", 0usize)).value(),
                Some("初回バックアップ")
            );
            assert!(window.try_find(("log-line", 1usize)).is_none());
        })
        .unwrap();

        sender
            .try_send(["次回バックアップ", "更新中", "更新完了", "再起動"].map(str::to_owned))
            .unwrap();
        app.run_until_parked();
        app.update_window(handle.into(), |_, window, cx| {
            window.draw(cx).clear(cx);
            assert_eq!(
                window.find(("log-line", 0usize)).value(),
                Some("次回バックアップ")
            );
            assert_eq!(
                window.find(("log-line", 1usize)).value(),
                Some("初回バックアップ")
            );
            assert!(window.try_find(("log-line", 2usize)).is_none());

            window.press("ctrl-a", cx);
            window.press("backspace", cx);
            assert_eq!(window.find(("log-line", 0usize)).value(), Some("再起動"));
            assert_eq!(
                window.find(("log-line", 7usize)).value(),
                Some("初回バックアップ")
            );
        })
        .unwrap();
    }
}
