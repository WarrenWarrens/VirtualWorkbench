use crate::{db, error::AppError, models::TelemetryReading, state::AppState};
use axum::{Json, extract::State, http::StatusCode};

//Runs each time the Arduino sends a reading.
pub async fn ingest(
    //The shared AppState (database and channel).
    State(state): State<AppState>,
    //The request's JSON as a TelemetryReading.
    //If a field is missing or wrong, axum rejects it before this function runs.
    Json(payload): Json<TelemetryReading>,
) -> Result<StatusCode, AppError> {
    //{:.3} shows the voltage to 3 decimal places.
    tracing::info!("raw: {}, voltage: {:.3}V", payload.raw, payload.voltage);

    //Save first. If it fails, ? returns a 500 and the reading isn't sent to the browsers.
    db::insert_reading(&state.db, &payload).await?;

    //Sends the reading to every open browser.
    //send gives an error if no browsers are open, that's fine so let _ ignores it.
    let _ = state.tx.send(payload);
    //Tells the Arduino it worked.
    Ok(StatusCode::OK)
}
