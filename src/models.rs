//Serialize: struct to JSON. Deserialize: JSON to struct.
use serde::{Deserialize, Serialize};

//One message from an Arduino, which can hold readings from many sensors.
//The same struct is used for the JSON coming in and the JSON sent to the browser.
//Clone is needed so each browser can get its own copy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryMessage {
    //Which board sent it, e.g. "uno-r4".
    pub device: String,
    //Vec (list), so one message can hold any number of readings.
    pub readings: Vec<Reading>,
}

//One value from one sensor.
//The Arduino picks the names, so the server never needs to know what circuit it is.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reading {
    //What was measured, e.g. "temperature".
    pub sensor: String,
    //f64 so it can hold any kind of number, buttons and switches can use 0 or 1.
    pub value: f64,
    //What the value is measured in, e.g. "V".
    //default makes this optional, it's left empty if the Arduino doesn't send one.
    #[serde(default)]
    pub unit: String,
}
