use tokio::sync::mpsc;
use tokio::time::{interval, Duration};

pub async fn run(tx: mpsc::Sender<()>) {
    // Note: tokio::time::interval fires the first tick immediately at t=0,
    // then every 100ms thereafter. This is expected behaviour.
    let mut ticker = interval(Duration::from_millis(100));
    loop {
        ticker.tick().await;
        if tx.send(()).await.is_err() {
            break; // receiver dropped — app is shutting down
        }
    }
}
