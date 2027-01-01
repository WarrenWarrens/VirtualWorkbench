use crate::models::TelemetryMessage;
use sqlx::SqlitePool;
//broadcast: a channel where every receiver gets a copy of each message.
use tokio::sync::broadcast;

//Everything the handlers need to share.
//Clone is needed as axum clones the state for each request.
//Cloning is cheap, the copies all share the same channel and database pool.
#[derive(Clone)]
pub struct AppState {
    //Sending side of the channel (tx = transmit).
    //New messages go in here to reach every open browser.
    pub tx: broadcast::Sender<TelemetryMessage>,
    //The database connections.
    pub db: SqlitePool,
}

impl AppState {
    //Builds the state, called once in main (and once for each test).
    pub fn new(db: SqlitePool) -> Self {
        //Holds up to 100 messages, a browser that falls further behind misses the oldest ones.
        //_rx (receiver) isn't needed, each browser makes its own by subscribing to tx.
        let (tx, _rx) = broadcast::channel(100);
        Self { tx, db }
    }
}
