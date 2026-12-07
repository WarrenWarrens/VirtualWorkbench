use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt; 
use virtualworkbench::{routes, state::AppState};
use tower::ServiceExt; 

fn test_app() -> (axum::Router, AppState) {
    let state = AppState::new();
    let app = routes::build(state.clone());
    (app, state)
}

#[tokio::test]
async fn health_returns_ok_json() {
    let (app, _) = test_app();

    let response = app
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["status"], "ok");
}

#[tokio::test]
async fn unknown_route_returns_404() {
    let (app, _) = test_app();

    let response = app
        .oneshot(Request::get("/nope").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn posted_reading_is_broadcast_to_subscribers() {
    let (app, state) = test_app();
    let mut rx = state.tx.subscribe();

    let request = Request::post("/api/telemetry")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"raw": 512, "voltage": 2.5}"#))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let reading = rx.recv().await.unwrap();
    assert_eq!(reading.raw, 512);
    assert!((reading.voltage - 2.5).abs() < f32::EPSILON);
}

#[tokio::test]
async fn invalid_reading_is_rejected() {
    let (app, _) = test_app();

    let request = Request::post("/api/telemetry")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"raw": 512}"#))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
