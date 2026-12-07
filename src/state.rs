use crate::models::TelemetryReading;
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct AppState {
    pub tx: broadcast::Sender<TelemetryReading>,
}

impl AppState {
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(100);
        Self { tx }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
