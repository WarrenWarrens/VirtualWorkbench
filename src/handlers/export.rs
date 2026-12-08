use crate::{db, error::AppError, state::AppState};
use axum::{
    extract::State,
    http::{HeaderName, header},
    response::IntoResponse,
};
use std::fmt::Write;

pub async fn export_csv(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let rows = db::all_readings(&state.db).await?;

    let mut csv = String::from("id,recorded_at,raw,voltage\n");
    for r in &rows {
        writeln!(csv, "{},{},{},{}", r.id, r.recorded_at, r.raw, r.voltage).unwrap();
    }

    let headers: [(HeaderName, &str); 2] = [
        (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
        (
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"readings.csv\"",
        ),
    ];
    Ok((headers, csv))
}
