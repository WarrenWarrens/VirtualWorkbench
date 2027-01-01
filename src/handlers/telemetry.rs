use crate::{db, error::AppError, models::TelemetryMessage, state::AppState};
use axum::{Json, extract::State, http::StatusCode};

//Runs each time the Arduino sends a message.
pub async fn ingest(
    //The shared AppState (database and channel).
    State(state): State<AppState>,
    //The request's JSON as a TelemetryMessage.
    //If a field is missing or wrong, axum rejects it before this function runs.
    Json(payload): Json<TelemetryMessage>,
) -> Result<StatusCode, AppError> {
    //Logs each reading on its own line.
    //{:.3} shows the value to 3 decimal places.
    for r in &payload.readings {
        tracing::info!("{} {}: {:.3} {}", payload.device, r.sensor, r.value, r.unit);
    }

    //Save first. If it fails, ? returns a 500 and the message isn't sent to the browsers.
    db::insert_message(&state.db, &payload).await?;

    //Sends the message to every open browser.
    //send gives an error if no browsers are open, that's fine so let _ ignores it.
    let _ = state.tx.send(payload);
    //Tells the Arduino it worked.
    Ok(StatusCode::OK)
}
