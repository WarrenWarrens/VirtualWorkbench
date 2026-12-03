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

async fn ingest_telemetry(
    State(state): State<AppState>,
    Json(payload): Json<TelemetryReading>,
) -> StatusCode {
    tracing::info!("raw: {}, voltage: {:.3}V", payload.raw, payload.voltage);

    let _ = state.tx.send(payload);

    StatusCode::OK
}

use axum::extract::{
    ws::{Message, WebSocket, WebSocketUpgrade},
    State,
};
use tokio::sync::broadcast;

#[derive(Clone)]
struct AppState {
    tx: broadcast::Sender<TelemetryReading>,
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: AppState) {
    let mut rx = state.tx.subscribe();

    loop {
        match rx.recv().await {
            Ok(reading) => {
                if let Ok(json) = serde_json::to_string(&reading) {
                    if socket.send(Message::Text(json.into())).await.is_err() {
                        break;
                    }
                }
            }

            Err(broadcast::error::RecvError::Lagged(skipped)) => {
                tracing::warn!("WebSocket client lagged, skipped {} frames", skipped);
            }
            Err(broadcast::error::RecvError::Closed) => break,
        }
    }
}


#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    init_tracing();

    let (tx, _rx) = broadcast::channel::<TelemetryReading>(100);
    let state = AppState { tx };

    let app = Router::new()
        .route("/", get_service(ServeFile::new("hello.html")))
        .route("/api/health", get(health))
        .route("/api/telemetry", post(ingest_telemetry))
        .route("/ws", get(ws_handler))
        .nest_service("/static", ServeDir::new("static"))
        .fallback(not_found)
        .layer(TraceLayer::new_for_http())
        .with_state(state);
    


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