//! The library crate: everything the server does, minus actually starting it.
//!
//! `main.rs` is a thin launcher. Integration tests in `tests/` can only
//! import from a *library* crate, which is why the logic lives here.

pub mod config;
pub mod db;
pub mod handlers;
pub mod models;
pub mod routes;
pub mod state;
pub mod error;
