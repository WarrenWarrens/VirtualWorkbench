use crate::{db, error::AppError, state::AppState};
use axum::{
    extract::State,
    http::{HeaderName, header},
    response::IntoResponse,
};
//Write: lets writeln! add text to a String.
use std::fmt::Write;

//Makes text safe to put in a CSV.
//A comma, quote or new line in a sensor's name would otherwise break up the columns.
fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        //Wraps the text in quotes, any quotes already inside get doubled.
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

//Sends every saved measurement as a CSV file download.
//State(state) pulls the shared AppState out of the request.
pub async fn export_csv(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    //If the database fails, ? returns an AppError, which becomes a 500.
    let rows = db::all_measurements(&state.db).await?;

    //Starts with the column names, then one line is added per measurement.
    let mut csv = String::from("id,recorded_at,device,sensor,value,unit\n");
    for r in &rows {
        //unwrap is fine here, writing to a String doesn't fail.
        writeln!(
            csv,
            "{},{},{},{},{},{}",
            r.id,
            r.recorded_at,
            csv_field(&r.device),
            csv_field(&r.sensor),
            r.value,
            csv_field(&r.unit),
        )
        .unwrap();
    }

    //Extra information for the browser about what it's being sent.
    let headers: [(HeaderName, &str); 2] = [
        //The content is CSV text.
        (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
        //Download it as readings.csv instead of showing it on the page.
        (
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"readings.csv\"",
        ),
    ];
    //axum turns the headers and the text into a response, status is 200 by default.
    Ok((headers, csv))
}
