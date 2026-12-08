use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt; 
use virtualworkbench::{db, routes, state::AppState};
use tower::ServiceExt; 

async fn test_app() -> (axum::Router, AppState) {
    let pool = db::connect("sqlite::memory:").await.unwrap();
    let state = AppState::new(pool);
    let app = routes::build(state.clone());
    (app, state)
}

fn post_reading(json: &'static str) -> Request<Body> {
    Request::post("/api/telemetry")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json))
        .unwrap()
}

async fn body_string(response: axum::response::Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[tokio::test]
async fn health_returns_ok_json() {
    let (app, _) = test_app().await;

    let response = app
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let json: serde_json::Value = serde_json::from_str(&body_string(response).await).unwrap();
    assert_eq!(json["status"], "ok");
}

#[tokio::test]
async fn unknown_route_returns_404() {
    let (app, _) = test_app().await;

    let response = app
        .oneshot(Request::get("/nope").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn posted_reading_is_broadcast_to_subscribers() {
    let (app, state) = test_app().await;
    let mut rx = state.tx.subscribe();

    let response = app
        .oneshot(post_reading(r#"{"raw": 512, "voltage": 2.5}"#))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let reading = rx.recv().await.unwrap();
    assert_eq!(reading.raw, 512);
    assert!((reading.voltage - 2.5).abs() < f32::EPSILON);
}

#[tokio::test]
async fn invalid_reading_is_rejected_and_not_stored() {
    let (app, state) = test_app().await;

    let response = app.oneshot(post_reading(r#"{"raw": 512}"#)).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    assert!(db::all_readings(&state.db).await.unwrap().is_empty());
}

#[tokio::test]
async fn posted_reading_is_saved_to_database() {
    let (app, state) = test_app().await;

    let response = app
        .oneshot(post_reading(r#"{"raw": 1023, "voltage": 3.3}"#))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let rows = db::all_readings(&state.db).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].raw, 1023);
    assert!((rows[0].voltage - 3.3).abs() < 0.001);
    assert!(!rows[0].recorded_at.is_empty());
}

#[tokio::test]
async fn voltage_keeps_its_decimal_value_in_csv() {
    let (app, _) = test_app().await;

    app.clone()
        .oneshot(post_reading(r#"{"raw": 700, "voltage": 3.1}"#))
        .await
        .unwrap();

    let response = app
        .oneshot(Request::get("/api/export.csv").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let csv = body_string(response).await;
    assert!(csv.lines().nth(1).unwrap().ends_with(",700,3.1"), "{csv}");
}

#[tokio::test]
async fn export_csv_returns_header_and_rows() {
    let (app, _) = test_app().await;

    for json in [
        r#"{"raw": 100, "voltage": 0.5}"#,
        r#"{"raw": 200, "voltage": 1.25}"#,
    ] {
        let r = app.clone().oneshot(post_reading(json)).await.unwrap();
        assert_eq!(r.status(), StatusCode::OK);
    }

    let response = app
        .oneshot(Request::get("/api/export.csv").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/csv; charset=utf-8"
    );
    assert!(
        response.headers()[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .contains("readings.csv")
    );

    let csv = body_string(response).await;
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines[0], "id,recorded_at,raw,voltage");
    assert_eq!(lines.len(), 3);
    assert!(lines[1].starts_with("1,") && lines[1].ends_with(",100,0.5"));
    assert!(lines[2].starts_with("2,") && lines[2].ends_with(",200,1.25"));
}
