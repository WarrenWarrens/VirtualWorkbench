use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryReading {
    pub raw: u16,
    pub voltage: f32,
}
