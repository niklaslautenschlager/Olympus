use tokio::sync::mpsc;
use tokio::time::{interval, Duration};

pub async fn run(tx: mpsc::Sender<()>) {
    let mut ticker = interval(Duration::from_millis(100));
    loop {
        ticker.tick().await;
        if tx.send(()).await.is_err() {
            break; // receiver dropped — app is shutting down
        }
    }
}
