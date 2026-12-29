//Lists the files in the handlers folder, each one handles a URL (or group of them).

//Any unknown URL, the 404 page.
pub mod fallback;
//Handles /api/health
pub mod health;
//Handles /api/telemetry
pub mod telemetry;
//Handles /ws
pub mod ws;
//Handles /api/export.csv
pub mod export;
