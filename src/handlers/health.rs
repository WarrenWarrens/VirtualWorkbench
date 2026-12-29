use axum::Json;
//Value: any JSON. json!: writes JSON directly in Rust.
use serde_json::{Value, json};

//Quick check that the server is running.
//Wrapping the result in Json sends it back as JSON.
pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "hello",
        //The version from Cargo.toml, added when the program is compiled.
        "version": env!("CARGO_PKG_VERSION"),
    }))
}
