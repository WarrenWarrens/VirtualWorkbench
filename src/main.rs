use axum::{
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get,get_service},
    Json, Router,
};
use std::net::SocketAddr;
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn init_tracing() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();
}

async fn health() -> Json<serde_json::Value>{
    Json(serde_json::json!({
        "status": "ok",
        "service":"hello",
        "version":env!("CARGO_PKG_VERSION")
    }))
}

async fn not_found() -> impl IntoResponse {
    let body = tokio::fs::read_to_string("404.html")
        .await
        .unwrap_or_else(|_| "<h1>404 Not Found</h1>".to_string());
    (StatusCode::NOT_FOUND, Html(body))
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TelemetryReading {
    raw: u16,
    voltage: f32,
}

use axum::routing::post;

async fn ingest_telemetry(Json(payload): Json<TelemetryReading>) -> StatusCode {
    tracing::info!(
        "Received -> raw: {}, voltage: {:.3}V",
        payload.raw,
        payload.voltage
    );
    StatusCode::OK
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    init_tracing();

    let app = Router::new()
        .route("/", get_service(ServeFile::new("hello.html")))
        .route("/api/health", get(health))
        .route("/api/telemetry", post(ingest_telemetry))
        .nest_service("/static", ServeDir::new("static"))
        .fallback(not_found)
        .layer(TraceLayer::new_for_http());


    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from(([0,0,0,0], port));

    // let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    tracing::info!("listening on http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}