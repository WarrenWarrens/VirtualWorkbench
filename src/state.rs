use crate::models::TelemetryReading;
use sqlx::SqlitePool;
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct AppState {
    pub tx: broadcast::Sender<TelemetryReading>,
    pub db: SqlitePool,
}

impl AppState {
    pub fn new(db: SqlitePool) -> Self {
        let (tx, _rx) = broadcast::channel(100);
        Self { tx, db }
    }
}
