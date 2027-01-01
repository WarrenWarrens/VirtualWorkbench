//WiFiS3: the WiFi library for the Uno R4 WiFi.
#include <WiFiS3.h>
//SECRET_SSID and SECRET_PASSWORD, in a separate file so they stay out of git.
#include "arduino_secrets.h"

// ---------- Network Config ----------
//The computer running the server, both need to be on the same network.
//To find it on Linux: ip -brief -4 addr
const char* SERVER_IP   = "192.168.68.57";
const int   SERVER_PORT = 3000;
//The name shown on the webpage, give each board a different one.
const char* DEVICE      = "uno-r4";

// ---------- Hardware Pins ----------
const int POT_PIN = A0;
const int LDR_PIN = A1;
const int BTN_PIN = 2;

// ---------- Sampling & ADC ----------
//The ADC gives 0 to 1023 (10 bit by default), for 0 to 5 volts.
const float ADC_MAX = 1023.0;
const float VREF    = 5.0;
//How often to send readings, in milliseconds.
const unsigned long SAMPLE_INTERVAL_MS = 250;
//A button's signal bounces for a moment when pressed, wait this long for it to settle.
const unsigned long DEBOUNCE_MS        = 30;

WiFiClient client;

unsigned long lastSampleMs   = 0;
unsigned long lastDebounceMs = 0;
//HIGH means not pressed, see INPUT_PULLUP in setup.
int lastRawBtn = HIGH;
int stableBtn  = HIGH;

// ---------- Building the Message ----------
//Makes the JSON for one sensor, the same shape as Reading in models.rs.
String readingJson(const char* sensor, float value, int decimals, const char* unit) {
  return "{\"sensor\":\"" + String(sensor) +
         "\",\"value\":"  + String(value, decimals) +
         ",\"unit\":\""   + String(unit) + "\"}";
}

//Reads every sensor and sends them all in one message.
//To add a sensor: read it here, then add another readingJson line.
void sendAllSensors() {
  float potVolts = analogRead(POT_PIN) * (VREF / ADC_MAX);
  //0 to 100% brightness.
  float lightPct = (analogRead(LDR_PIN) / ADC_MAX) * 100.0;
  //LOW means pressed, so flip it: 1 = pressed, 0 = released.
  int pressed = (stableBtn == LOW) ? 1 : 0;

  //Same shape as TelemetryMessage in models.rs.
  //Every reading needs a "," after it, apart from the last.
  String body = "{\"device\":\"" + String(DEVICE) + "\",\"readings\":[" +
                readingJson("potentiometer", potVolts, 3, "V") + "," +
                readingJson("light", lightPct, 1, "%") + "," +
                readingJson("button", pressed, 0, "") +
                "]}";
  postJson(body);
}

// ---------- Sending the Message ----------
//Sends the JSON to the server as a HTTP POST request.
void postJson(const String& body) {
  if (!client.connect(SERVER_IP, SERVER_PORT)) {
    Serial.println("Can't reach the server. Is it running, and is SERVER_IP right?");
    return;
  }

  //Built as one piece of text, as many small sends are slower.
  //\r\n ends each line, and the empty line separates the headers from the JSON.
  String request = "POST /api/telemetry HTTP/1.1\r\n"
                   "Host: " + String(SERVER_IP) + "\r\n"
                   "Content-Type: application/json\r\n"
                   "Content-Length: " + String(body.length()) + "\r\n"
                   "Connection: close\r\n"
                   "\r\n" + body;
  client.print(request);

  //Waits (up to 1 second) for the reply, e.g. "HTTP/1.1 200 OK".
  //Hanging up before then could stop the server from saving the readings.
  String reply = client.readStringUntil('\n');
  client.stop();

  if (reply.indexOf(" 200") < 0) {
    Serial.print("Server didn't accept the message, it replied: ");
    Serial.println(reply);
  }
}

// ---------- Setup & Loop ----------
//Runs once when the board starts.
void setup() {
  Serial.begin(115200);
  //Waits up to 3 seconds for the Serial Monitor, then carries on without it.
  unsigned long start = millis();
  while (!Serial && millis() - start < 3000) {}

  //Keeps the pin HIGH until the button connects it to GND, so no resistor is needed.
  pinMode(BTN_PIN, INPUT_PULLUP);
  stableBtn  = digitalRead(BTN_PIN);
  lastRawBtn = stableBtn;

  Serial.print("Connecting to WiFi: ");
  Serial.println(SECRET_SSID);
  //Keeps trying until it works, a wrong password will print dots forever.
  while (WiFi.begin(SECRET_SSID, SECRET_PASSWORD) != WL_CONNECTED) {
    Serial.print(".");
    delay(500);
  }

  Serial.println("\nWiFi connected!");
  Serial.print("Arduino IP: ");
  Serial.println(WiFi.localIP());
}

//Runs over and over after setup.
void loop() {
  unsigned long now = millis();

  //Restarts the debounce timer each time the button's signal changes.
  int rawBtn = digitalRead(BTN_PIN);
  if (rawBtn != lastRawBtn) {
    lastDebounceMs = now;
    lastRawBtn = rawBtn;
  }

  //The button only counts as changed once it has settled.
  bool buttonChanged = (now - lastDebounceMs) > DEBOUNCE_MS && rawBtn != stableBtn;
  if (buttonChanged) stableBtn = rawBtn;

  //Sends on a timer, or straight away if the button changed.
  if (buttonChanged || now - lastSampleMs >= SAMPLE_INTERVAL_MS) {
    lastSampleMs = now;
    sendAllSensors();
  }
}
