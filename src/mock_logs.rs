use std::time::Duration;
use tokio::{
    runtime::{Builder, Handle, Runtime},
    sync::mpsc,
    time::MissedTickBehavior,
};

pub const LOG_BATCH_INTERVAL: Duration = Duration::from_millis(250);
pub const LOG_BATCH_SIZE: usize = 4;
pub type LogBatch = [String; LOG_BATCH_SIZE];

pub fn runtime() -> std::io::Result<Runtime> {
    Builder::new_multi_thread()
        .worker_threads(1)
        .enable_time()
        .build()
}

pub fn subscribe(runtime: &Handle) -> mpsc::Receiver<LogBatch> {
    let (sender, receiver) = mpsc::channel(4);
    runtime.spawn(produce_mock_logs(sender, LOG_BATCH_INTERVAL));
    receiver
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
