use std::str::FromStr;

use sqlx::{
    FromRow, SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

use crate::models::TelemetryReading;

#[derive(Debug, FromRow)]
pub struct StoredReading {
    pub id: i64,
    pub recorded_at: String,
    pub raw: i64,
    pub voltage: f64,
}

pub async fn connect(url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?.create_if_missing(true);
    let max = if url.contains(":memory:") { 1 } else { 5 };
    let pool = SqlitePoolOptions::new()
        .max_connections(max)
        .connect_with(options)
        .await?;
    init_schema(&pool).await?;
    Ok(pool)
}

async fn init_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS readings (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            recorded_at TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
            raw         INTEGER NOT NULL,
            voltage     REAL    NOT NULL
        )",
    )
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn insert_reading(
    pool: &SqlitePool,
    reading: &TelemetryReading,
) -> Result<(), sqlx::Error>
{

    let voltage: f64 = reading
        .voltage
        .to_string()
        .parse()
        .unwrap_or(reading.voltage as f64);

    sqlx::query("INSERT INTO readings (raw, voltage) VALUES (?, ?)")
        .bind(reading.raw as i64)
        .bind(voltage)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn all_readings(pool: &SqlitePool) -> Result<Vec<StoredReading>, sqlx::Error> {
    sqlx::query_as::<_, StoredReading>(
        "SELECT id, recorded_at, raw, voltage FROM readings ORDER BY id",
    )
        .fetch_all(pool)
        .await
}