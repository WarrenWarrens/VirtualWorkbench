//FromStr: lets SqliteConnectOptions be built from text (the database URL).
use std::str::FromStr;

//FromRow: turns a database row into a struct.
//SqlitePool: a group of reusable database connections.
use sqlx::{
    FromRow, SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

use crate::models::TelemetryReading;

//One row from the readings table.
//Separate from TelemetryReading, as the database adds the id and time itself.
//FromRow matches the columns to the fields by name.
#[derive(Debug, FromRow)]
pub struct StoredReading {
    //Unique number for each reading, made by the database.
    pub id: i64,
    //When the reading was saved (UTC), made by the database.
    pub recorded_at: String,
    //i64 and f64 as SQLite stores its numbers as 64 bit.
    pub raw: i64,
    pub voltage: f64,
}

//Opens the database and makes sure the table exists.
//Returns the pool that the rest of the program uses.
pub async fn connect(url: &str) -> Result<SqlitePool, sqlx::Error> {
    //Reads the URL, and creates the database file if it isn't there.
    //? means: if this fails, stop here and return the error.
    let options = SqliteConnectOptions::from_str(url)?.create_if_missing(true);
    //An in-memory database (used by the tests) only exists inside its own connection.
    //More than 1 connection would mean several separate, empty databases.
    let max = if url.contains(":memory:") { 1 } else { 5 };
    //Opens the pool, with a limit on how many connections it can have.
    let pool = SqlitePoolOptions::new()
        .max_connections(max)
        .connect_with(options)
        .await?;
    //Creates the table before anything tries to use it.
    init_schema(&pool).await?;
    Ok(pool)
}

//Creates the readings table.
//Not pub, only this file needs it.
//IF NOT EXISTS makes it safe to run on every start, old data is kept.
//strftime fills in the current UTC time when no time is given.
async fn init_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS readings (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            recorded_at TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
            raw         INTEGER NOT NULL,
            voltage     REAL    NOT NULL
        )",
    )
        //Runs the SQL, used when no rows are needed back.
        .execute(pool)
        .await?;
    Ok(())
}

//Saves one reading to the database.
pub async fn insert_reading(
    pool: &SqlitePool,
    reading: &TelemetryReading,
) -> Result<(), sqlx::Error>
{

    //Converts f32 to f64 by going through text.
    //Converting directly would turn 3.1 into 3.0999999046..., text keeps it as 3.1.
    //unwrap_or is the backup, a direct conversion if the text can't be read.
    let voltage: f64 = reading
        .voltage
        .to_string()
        .parse()
        .unwrap_or(reading.voltage as f64);

    //Each ? is filled in by a .bind(), in order.
    //Keeps the values separate from the SQL, which prevents SQL injection.
    //id and recorded_at are left out as the database fills them in.
    sqlx::query("INSERT INTO readings (raw, voltage) VALUES (?, ?)")
        .bind(reading.raw as i64)
        .bind(voltage)
        .execute(pool)
        .await?;
    Ok(())
}

//Gets every reading, oldest first.
pub async fn all_readings(pool: &SqlitePool) -> Result<Vec<StoredReading>, sqlx::Error> {
    //query_as turns each row into a StoredReading.
    //The _ lets Rust work out the database type itself.
    sqlx::query_as::<_, StoredReading>(
        "SELECT id, recorded_at, raw, voltage FROM readings ORDER BY id",
    )
        //Loads all the rows into memory as a Vec (list).
        .fetch_all(pool)
        .await
}