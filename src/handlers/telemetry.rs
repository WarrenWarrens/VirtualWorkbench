use crate::{models::TelemetryReading, state::AppState};
use axum::{Json, extract::State, http::StatusCode};

pub async fn ingest(
    State(state): State<AppState>,
    Json(payload): Json<TelemetryReading>,
) -> StatusCode {
    tracing::info!("raw: {}, voltage: {:.3}V", payload.raw, payload.voltage);
    let _ = state.tx.send(payload);
    StatusCode::OK
}
