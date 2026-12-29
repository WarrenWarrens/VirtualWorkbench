//Serialize: struct to JSON. Deserialize: JSON to struct.
use serde::{Deserialize, Serialize};

//One reading from the Arduino.
//The same struct is used for the JSON coming in and the JSON sent to the browser.
//Clone is needed so each browser can get its own copy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryReading {
    //The number straight from the Arduino's ADC (Analog to Digital Converter).
    //u16: whole number from 0 to 65535.
    pub raw: u16,
    //The reading in volts, already worked out before it gets sent here.
    pub voltage: f32,
}
