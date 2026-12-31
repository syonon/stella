use std::{collections::VecDeque, time::Duration};
use tokio::{sync::mpsc, time::MissedTickBehavior};

pub const RETAINED_LOG_LINES: usize = 200;
pub const LOG_BATCH_INTERVAL: Duration = Duration::from_millis(250);
pub const LOG_BATCH_SIZE: usize = 4;
pub type LogBatch = [String; LOG_BATCH_SIZE];

#[derive(Default)]
pub struct RecentLogs {
    lines: VecDeque<String>,
}

impl RecentLogs {
    pub fn append(&mut self, lines: impl IntoIterator<Item = String>) {
        for line in lines {
            if self.lines.len() == RETAINED_LOG_LINES {
                self.lines.pop_front();
            }
            self.lines.push_back(line);
        }
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn matching<'a>(&'a self, query: &'a str) -> impl Iterator<Item = &'a str> {
        self.lines
            .iter()
            .rev()
            .filter(move |line| line.contains(query))
            .map(String::as_str)
    }
}

pub async fn produce_mock_logs(sender: mpsc::Sender<LogBatch>, interval: Duration) {
    let mut ticker = tokio::time::interval(interval);
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut sequence = 0_u64;
    loop {
        ticker.tick().await;
        let batch = std::array::from_fn(|_| {
            sequence += 1;
            let message = if sequence.is_multiple_of(5) {
                "バックアップ完了"
            } else {
                "サーバー稼働中"
            };
            format!("#{sequence:06}  {message}")
        });
        if sender.send(batch).await.is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_only_the_newest_lines_across_batches() {
        let mut logs = RecentLogs::default();
        logs.append((1..=200).map(|number| format!("ログ {number}")));
        logs.append((201..=204).map(|number| format!("ログ {number}")));

        let expected = (5..=204)
            .rev()
            .map(|number| format!("ログ {number}"))
            .collect::<Vec<_>>();
        assert_eq!(logs.matching("").collect::<Vec<_>>(), expected);
    }

    #[test]
    fn search_includes_matching_arrivals_and_clearing_restores_retained_lines() {
        let mut logs = RecentLogs::default();
        logs.append(["初回バックアップ".into(), "稼働中".into()]);
        assert_eq!(
            logs.matching("バックアップ").collect::<Vec<_>>(),
            ["初回バックアップ"]
        );

        logs.append(["次回バックアップ".into(), "再起動".into()]);
        assert_eq!(
            logs.matching("バックアップ").collect::<Vec<_>>(),
            ["次回バックアップ", "初回バックアップ"]
        );
        assert_eq!(
            logs.matching("").collect::<Vec<_>>(),
            ["再起動", "次回バックアップ", "稼働中", "初回バックアップ"]
        );
    }

    #[test]
    fn delivers_successive_batches_and_stops_when_the_receiver_closes() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();

        runtime.block_on(async {
            let (sender, mut receiver) = mpsc::channel(1);
            let producer = tokio::spawn(produce_mock_logs(sender, Duration::from_millis(5)));

            tokio::time::timeout(Duration::from_secs(5), async {
                let first = receiver.recv().await.unwrap();
                assert_eq!(first[0], "#000001  サーバー稼働中");

                let second = receiver.recv().await.unwrap();
                assert_eq!(second[0], "#000005  バックアップ完了");

                drop(receiver);
                producer.await.unwrap();
            })
            .await
            .unwrap();
        });
    }
}
