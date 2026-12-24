//imports the library from config, db, routes files like any external crate
use virtualworkbench::{config, db, routes, state::AppState};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    config::init_tracing();

    let db = db::connect(&config::database_url())
        .await
        .expect("failed to open database ");

    let state = AppState::new(db);
    let app = routes::build(state);

    let addr = config::bind_addr();
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind address");

    tracing::info!("listening on http://{addr}");
    axum::serve(listener, app).await.expect("server error");
}
