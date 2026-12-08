use axum::{
    Router,
    routing::{get, get_service, post},
};
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{handlers, state::AppState};

pub fn build(state: AppState) -> Router {
    Router::new()
        .route("/", get_service(ServeFile::new("hello.html")))
        .route("/api/health", get(handlers::health::health))
        .route("/api/telemetry", post(handlers::telemetry::ingest))
        .route("/api/export.csv", get(handlers::export::export_csv))
        .route("/ws", get(handlers::ws::ws_handler))
        .nest_service("/static", ServeDir::new("static"))
        .fallback(handlers::fallback::not_found)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
