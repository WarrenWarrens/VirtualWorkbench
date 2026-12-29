//These tests call the app directly, no network port or Arduino needed.
//Run them with: cargo test
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
//BodyExt: adds .collect(), for reading a whole response body.
use http_body_util::BodyExt; 
use virtualworkbench::{db, routes, state::AppState};
//ServiceExt: adds .oneshot(), for sending one request to the app.
use tower::ServiceExt; 

//Builds a fresh app with its own empty in-memory database.
//Each test calls this, so they can't affect each other.
//State is also returned so tests can look at the database and channel.
async fn test_app() -> (axum::Router, AppState) {
    let pool = db::connect("sqlite::memory:").await.unwrap();
    let state = AppState::new(pool);
    let app = routes::build(state.clone());
    (app, state)
}

//Builds a fake Arduino request, holding the given JSON.
fn post_reading(json: &'static str) -> Request<Body> {
    Request::post("/api/telemetry")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json))
        .unwrap()
}

//Reads a response's body as text.
async fn body_string(response: axum::response::Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

//Health page should give a 200 and say "ok".
//#[tokio::test] is needed for tests that use async.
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

//A URL that doesn't exist should give a 404.
#[tokio::test]
async fn unknown_route_returns_404() {
    let (app, _) = test_app().await;

    let response = app
        .oneshot(Request::get("/nope").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

//A reading that gets posted should reach anyone listening on the channel.
#[tokio::test]
async fn posted_reading_is_broadcast_to_subscribers() {
    let (app, state) = test_app().await;
    //Has to subscribe before posting, or the reading would be missed.
    let mut rx = state.tx.subscribe();

    let response = app
        .oneshot(post_reading(r#"{"raw": 512, "voltage": 2.5}"#))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let reading = rx.recv().await.unwrap();
    assert_eq!(reading.raw, 512);
    //Decimals aren't always exact, so check they're close enough instead of equal.
    assert!((reading.voltage - 2.5).abs() < f32::EPSILON);
}

//JSON with no voltage should be rejected (422) and not saved.
#[tokio::test]
async fn invalid_reading_is_rejected_and_not_stored() {
    let (app, state) = test_app().await;

    let response = app.oneshot(post_reading(r#"{"raw": 512}"#)).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    assert!(db::all_readings(&state.db).await.unwrap().is_empty());
}

//A reading that gets posted should be saved, with a time added.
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

//3.1 should come out as 3.1, not 3.0999999046...
//Checks the f32 to f64 conversion in db.rs.
#[tokio::test]
async fn voltage_keeps_its_decimal_value_in_csv() {
    let (app, _) = test_app().await;

    //oneshot uses up the app, so clone it when sending more than one request.
    app.clone()
        .oneshot(post_reading(r#"{"raw": 700, "voltage": 3.1}"#))
        .await
        .unwrap();

    let response = app
        .oneshot(Request::get("/api/export.csv").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let csv = body_string(response).await;
    //nth(1) is the second line, the first is the column names.
    //{csv} prints the whole file if the test fails.
    assert!(csv.lines().nth(1).unwrap().ends_with(",700,3.1"), "{csv}");
}

//The export should have the right headers, column names and rows.
#[tokio::test]
async fn export_csv_returns_header_and_rows() {
    let (app, _) = test_app().await;

    //Post two readings to have something to export.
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
    //Column names + 2 readings.
    assert_eq!(lines.len(), 3);
    assert!(lines[1].starts_with("1,") && lines[1].ends_with(",100,0.5"));
    assert!(lines[2].starts_with("2,") && lines[2].ends_with(",200,1.25"));
}
