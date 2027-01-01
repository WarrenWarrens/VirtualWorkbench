//FromStr: lets SqliteConnectOptions be built from text (the database URL).
use std::str::FromStr;

//FromRow: turns a database row into a struct.
//SqlitePool: a group of reusable database connections.
use sqlx::{
    FromRow, SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

use crate::models::TelemetryMessage;

//One row from the measurements table.
//Separate from Reading, as the database adds the id and time itself.
//FromRow matches the columns to the fields by name.
#[derive(Debug, FromRow)]
pub struct StoredMeasurement {
    //Unique number for each measurement, made by the database.
    pub id: i64,
    //When the measurement was saved (UTC), made by the database.
    pub recorded_at: String,
    //The rest comes from the Arduino's message.
    pub device: String,
    pub sensor: String,
    pub value: f64,
    pub unit: String,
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

//Creates the measurements table.
//Not pub, only this file needs it.
//IF NOT EXISTS makes it safe to run on every start, old data is kept.
//strftime fills in the current UTC time when no time is given.
//The older readings table (raw, voltage) isn't used anymore, but is left alone if it's there.
async fn init_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    //One row per value, so a new sensor is just more rows and never a new column.
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS measurements (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            recorded_at TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
            device      TEXT    NOT NULL,
            sensor      TEXT    NOT NULL,
            value       REAL    NOT NULL,
            unit        TEXT    NOT NULL
        )",
    )
        //Runs the SQL, used when no rows are needed back.
        .execute(pool)
        .await?;
    Ok(())
}

//Saves every reading in a message to the database.
pub async fn insert_message(
    pool: &SqlitePool,
    message: &TelemetryMessage,
) -> Result<(), sqlx::Error> {
    //Transaction: groups the inserts so either all of them are saved, or none are.
    //If ? returns early below, everything in it is undone.
    let mut tx = pool.begin().await?;

    for reading in &message.readings {
        //Each ? is filled in by a .bind(), in order.
        //Keeps the values separate from the SQL, which prevents SQL injection.
        //id and recorded_at are left out as the database fills them in.
        sqlx::query("INSERT INTO measurements (device, sensor, value, unit) VALUES (?, ?, ?, ?)")
            .bind(&message.device)
            .bind(&reading.sensor)
            .bind(reading.value)
            .bind(&reading.unit)
            //Runs inside the transaction, instead of directly on the pool.
            .execute(&mut *tx)
            .await?;
    }

    //Nothing is really saved until this point.
    tx.commit().await?;
    Ok(())
}

//Gets every measurement, oldest first.
pub async fn all_measurements(pool: &SqlitePool) -> Result<Vec<StoredMeasurement>, sqlx::Error> {
    //query_as turns each row into a StoredMeasurement.
    //The _ lets Rust work out the database type itself.
    sqlx::query_as::<_, StoredMeasurement>(
        "SELECT id, recorded_at, device, sensor, value, unit FROM measurements ORDER BY id",
    )
        //Loads all the rows into memory as a Vec (list).
        .fetch_all(pool)
        .await
}
