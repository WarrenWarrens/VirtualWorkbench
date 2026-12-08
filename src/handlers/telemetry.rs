use crate::{db, error::AppError, models::TelemetryReading, state::AppState};
use axum::{Json, extract::State, http::StatusCode};

pub async fn ingest(
    State(state): State<AppState>,
    Json(payload): Json<TelemetryReading>,
) -> Result<StatusCode, AppError> {
    tracing::info!("raw: {}, voltage: {:.3}V", payload.raw, payload.voltage);

    db::insert_reading(&state.db, &payload).await?;

    let _ = state.tx.send(payload);
    Ok(StatusCode::OK)
}
