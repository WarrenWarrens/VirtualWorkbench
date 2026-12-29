//SocketAddr: an IP address and a port together.
//tracing_subscriber: decides which logs get shown and prints them.
use std::net::SocketAddr;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

//Sets up logging for the whole program.
//Called once in main, calling it twice would crash (panic).
pub fn init_tracing() {
    //Uses RUST_LOG from the environment (or .env) to pick what gets logged.
    //If it isn't set: show info and above, plus debug for tower_http (the request logs).
    let filter = std::env::var("RUST_LOG").unwrap_or_else(|_| "info,tower_http=debug".into());
    //Registry is the base, each .with() adds a piece on top of it.
    tracing_subscriber::registry()
        //Drops any logs the filter doesn't allow.
        .with(EnvFilter::new(filter))
        //Formats the logs and prints them to the terminal.
        .with(tracing_subscriber::fmt::layer())
        //Makes this the logger for the whole program.
        .init();
}

//Where the database is.
//Uses DATABASE_URL if set, otherwise telemetry.db in the folder the server is run from.
pub fn database_url() -> String {
    std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://telemetry.db".into())
}

//The address and port the server listens on.
pub fn bind_addr() -> SocketAddr {
    //u16 as port numbers only go from 0 to 65535.
    let port: u16 = std::env::var("PORT")
        //Turns the Result into an Option, a missing PORT becomes None.
        .ok()
        //Text to number, also None if PORT isn't a valid number.
        .and_then(|p| p.parse().ok())
        //Any None from above ends up as port 3000.
        .unwrap_or(3000);
    //0.0.0.0 means accept connections from any network, not just this computer.
    //Needed so the Arduino can reach the server.
    SocketAddr::from(([0, 0, 0, 0], port))
}
