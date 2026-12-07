use virtualworkbench::{config, routes, state::AppState};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    config::init_tracing();

    let state = AppState::new();
    let app = routes::build(state);

    let addr = config::bind_addr();
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind address");

    tracing::info!("listening on http://{addr}");
    axum::serve(listener, app).await.expect("server error");
}
