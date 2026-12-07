use axum::{
    http::StatusCode,
    response::{Html, IntoResponse},
};

pub async fn not_found() -> impl IntoResponse {
    let body = tokio::fs::read_to_string("404.html")
        .await
        .unwrap_or_else(|_| "<h1>404 Not Found</h1>".to_string());
    (StatusCode::NOT_FOUND, Html(body))
}
