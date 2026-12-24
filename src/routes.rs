use axum::{
    Router,
    routing::{get, get_service, post},
};

use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{handlers, state::AppState};


//Builds the URL address and handler table.
//Separate function not inside Main, done so tests
//can build the app without needing to open a network port.
pub fn build(state: AppState) -> Router {
    Router::new()
        //Registration order does not matter as axum matches on the path itself.

        //Main webpage.
        .route("/", get_service(ServeFile::new("hello.html")))

        //"Am I up?" page.
        .route("/api/health", get(handlers::health::health))

        //Connecting the Arduino to the server.
        .route("/api/telemetry", post(handlers::telemetry::ingest))

        //Downloading data.
        .route("/api/export.csv", get(handlers::export::export_csv))

        //Connecting the server to the browser, live in realtime.
        .route("/ws", get(handlers::ws::ws_handler))

        //Runs the static style for the webpages.
        .nest_service("/static", ServeDir::new("static"))

        //Any other URL's.
        .fallback(handlers::fallback::not_found)

        //Layer wraps everything registered above it, position matters.
        //This layer specifically logs each request and its response.
        .layer(TraceLayer::new_for_http())

        //Goes last, position matters.
        //Gives every handler access to AppState.
        //Axum clones the state for each request.
        .with_state(state)
}
