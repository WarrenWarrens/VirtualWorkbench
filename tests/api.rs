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
fn post_message(json: &'static str) -> Request<Body> {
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

//A message that gets posted should reach anyone listening on the channel.
#[tokio::test]
async fn posted_message_is_broadcast_to_subscribers() {
    let (app, state) = test_app().await;
    //Has to subscribe before posting, or the message would be missed.
    let mut rx = state.tx.subscribe();

    let response = app
        .oneshot(post_message(
            r#"{"device": "uno-r4", "readings": [{"sensor": "pot", "value": 2.5, "unit": "V"}]}"#,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let message = rx.recv().await.unwrap();
    assert_eq!(message.device, "uno-r4");
    assert_eq!(message.readings.len(), 1);
    assert_eq!(message.readings[0].sensor, "pot");
    assert_eq!(message.readings[0].value, 2.5);
    assert_eq!(message.readings[0].unit, "V");
}

//Bad messages should be rejected (422), with nothing saved.
#[tokio::test]
async fn invalid_message_is_rejected_and_not_stored() {
    let (app, state) = test_app().await;

    for json in [
        //The old format, from before there were sensor names.
        r#"{"raw": 512, "voltage": 2.5}"#,
        //The second reading has no value, so the good first one isn't saved either.
        r#"{"device": "uno-r4", "readings": [{"sensor": "a", "value": 1}, {"sensor": "b"}]}"#,
        //The value is text and not a number.
        r#"{"device": "uno-r4", "readings": [{"sensor": "a", "value": "high"}]}"#,
    ] {
        //oneshot uses up the app, so clone it when sending more than one request.
        let response = app.clone().oneshot(post_message(json)).await.unwrap();
        assert_eq!(
            response.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{json}"
        );
    }

    assert!(db::all_measurements(&state.db).await.unwrap().is_empty());
}

//One message with several sensors should save one row for each of them.
#[tokio::test]
async fn every_sensor_in_a_message_is_saved() {
    let (app, state) = test_app().await;

    //The button has no unit, to check that it's optional.
    let response = app
        .oneshot(post_message(
            r#"{"device": "uno-r4", "readings": [
                {"sensor": "pot", "value": 3.3, "unit": "V"},
                {"sensor": "temperature", "value": -4.5, "unit": "°C"},
                {"sensor": "button", "value": 1}
            ]}"#,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let rows = db::all_measurements(&state.db).await.unwrap();
    //Turns the rows into tuples, so they can all be compared at once.
    let saved: Vec<(&str, f64, &str)> = rows
        .iter()
        .map(|r| (r.sensor.as_str(), r.value, r.unit.as_str()))
        .collect();
    assert_eq!(
        saved,
        [
            ("pot", 3.3, "V"),
            ("temperature", -4.5, "°C"),
            ("button", 1.0, "")
        ]
    );
    assert!(
        rows.iter()
            .all(|r| r.device == "uno-r4" && !r.recorded_at.is_empty())
    );
}

//The export should have the right headers, column names and rows.
#[tokio::test]
async fn export_csv_returns_header_and_rows() {
    let (app, _) = test_app().await;

    //Post two messages to have something to export.
    //The second has a comma and quotes in its name, which need to be made safe.
    for json in [
        r#"{"device": "uno-r4", "readings": [{"sensor": "pot", "value": 3.1, "unit": "V"}]}"#,
        r#"{"device": "uno-r4", "readings": [{"sensor": "room \"A\", door", "value": 0}]}"#,
    ] {
        let r = app.clone().oneshot(post_message(json)).await.unwrap();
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
    assert_eq!(lines[0], "id,recorded_at,device,sensor,value,unit");
    //Column names + 2 measurements.
    assert_eq!(lines.len(), 3);
    assert!(
        lines[1].starts_with("1,") && lines[1].ends_with(",uno-r4,pot,3.1,V"),
        "{csv}"
    );
    assert!(
        lines[2].starts_with("2,") && lines[2].ends_with(r#",uno-r4,"room ""A"", door",0,"#),
        "{csv}"
    );
}
