use axum::{
    http::StatusCode,
    response::{Html, IntoResponse},
};

//Runs for any URL that isn't in routes.rs.
pub async fn not_found() -> impl IntoResponse {
    //Reads the 404 page, or uses a basic one if the file can't be read.
    let body = tokio::fs::read_to_string("404.html")
        .await
        .unwrap_or_else(|_| "<h1>404 Not Found</h1>".to_string());
    //Html tells the browser to show it as a webpage and not plain text.
    (StatusCode::NOT_FOUND, Html(body))
}
