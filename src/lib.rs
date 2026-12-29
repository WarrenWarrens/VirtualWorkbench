//! The library crate: everything the server does, minus actually starting it.
//!
//! `main.rs` is a thin launcher. Integration tests in `tests/` can only
//! import from a *library* crate, which is why the logic lives here.

//Each line adds a file (or folder) to the library.
//pub lets main.rs and the tests use them.

//Settings: logging, database URL, address and port.
pub mod config;
//Everything that talks to the database.
pub mod db;
//The functions that run for each URL.
pub mod handlers;
//The shape of the data sent by the Arduino.
pub mod models;
//Connects each URL to its handler.
pub mod routes;
//What is shared between all the handlers.
pub mod state;
//Turns errors into HTTP responses.
pub mod error;
