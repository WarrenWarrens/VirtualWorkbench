# Virtual Workbench

[![CI](https://github.com/WarrenWarrens/Hello/actions/workflows/ci.yml/badge.svg)](https://github.com/WarrenWarrens/Hello/actions/workflows/ci.yml)

Live graphs for Arduino sensors. An Arduino UNO R4 WiFi sends its readings over Wi-Fi to a server written in Rust, which saves them and shows them in the browser as they arrive.

<!-- SCREENSHOT: save it as docs/screenshot.png, then replace this line with:
![Live sensor graphs in the browser](docs/screenshot.png)
-->

- **Live:** readings are pushed to the page over a WebSocket, with no refreshing.
- **Works with any sensor:** the Arduino names its own readings, so new sensors and boards need no server changes.
- **Saved:** every reading goes into a SQLite database and can be downloaded as a CSV file.

## How it works

```mermaid
flowchart LR
    S[Sensors] --> A[Arduino UNO R4 WiFi]
    A -->|JSON over HTTP| R[Rust server]
    R --> D[(SQLite)]
    R -->|WebSocket| W[Live graphs]
    D --> C[CSV download]
```

The Arduino sends a message every 250 ms, and straight away when the button changes. The server saves each message before sending it to any open browsers.

## Hardware

- Arduino UNO R4 WiFi
- Potentiometer (10 kΩ)
- Light sensor (LDR)
- 10 kΩ resistor
- Push button
- Breadboard and jumper wires

### Wiring

<!-- PHOTO: save it as docs/breadboard.jpg, then replace this line with:
![The circuit on a breadboard](docs/breadboard.jpg)
-->

| Part | Connects to |
|---|---|
| Potentiometer, outer legs | 5V and GND |
| Potentiometer, middle leg | A0 |
| Light sensor, leg 1 | 5V |
| Light sensor, leg 2 | A1, in the same breadboard row as the resistor |
| 10 kΩ resistor | From the A1 row to GND |
| Button | D2 and GND, on opposite corners |

```text
5V ───┬──────────────┐
      │              │
    [POT]──► A0    [LDR]
      │              │
      │              ├──► A1       D2 ◄──┐
      │              │                   │
      │           [10 kΩ]             [BUTTON]
      │              │                   │
GND ──┴──────────────┴───────────────────┘
```

The button needs no resistor, as it uses the one built into the Arduino (`INPUT_PULLUP`).

## Getting started

You need [Rust](https://rustup.rs) and the [Arduino IDE](https://www.arduino.cc/en/software) with the **Arduino UNO R4 Boards** package. The Arduino and the computer must be on the same network, and the board only supports 2.4 GHz Wi-Fi.

### 1. Start the server

```bash
git clone https://github.com/WarrenWarrens/Hello.git
cd Hello
cargo run
```

Open <http://127.0.0.1:3000>. The page waits for the first reading.

### 2. Try it without an Arduino (optional)

```bash
curl -X POST http://127.0.0.1:3000/api/telemetry \
  -H 'Content-Type: application/json' \
  -d '{"device":"test","readings":[{"sensor":"temperature","value":21.5,"unit":"°C"}]}'
```

A `test / temperature` graph should appear on the page.

### 3. Set up the Arduino

1. Create `arduino/workbench/arduino_secrets.h` with your Wi-Fi details. Git ignores this file.

   ```cpp
   #define SECRET_SSID "your network name"
   #define SECRET_PASSWORD "your password"
   ```

2. Open `arduino/workbench/workbench.ino` and set `SERVER_IP` to your computer's address on the network. On Linux, `ip -brief -4 addr` shows it.
3. Upload the sketch to the board.

### Settings

These are optional, and can be set in `.env` or as environment variables.

| Name | Default | Purpose |
|---|---|---|
| `PORT` | `3000` | Port the server listens on |
| `DATABASE_URL` | `sqlite://telemetry.db` | Where readings are saved |
| `RUST_LOG` | `info,tower_http=debug` | How much is logged |

## API

| Method | Path | Purpose |
|---|---|---|
| `GET` | `/` | Live graphs |
| `POST` | `/api/telemetry` | Receives readings from a board |
| `GET` | `/api/export.csv` | Downloads every saved reading |
| `GET` | `/api/health` | Checks that the server is running |
| `GET` | `/ws` | WebSocket that sends each new message to the browser |

### Message format

One message can hold any number of readings. `unit` is optional.

```json
{
  "device": "uno-r4",
  "readings": [
    { "sensor": "potentiometer", "value": 3.602, "unit": "V" },
    { "sensor": "button", "value": 1 }
  ]
}
```

The server replies `200` once the readings are saved. If a field is missing or has the wrong type it replies `422`, and nothing from that message is saved.

### Adding a sensor

Read it in `sendAllSensors()` in the sketch, then add another `readingJson(...)` line. Its graph appears by itself.

## Testing

```bash
cargo test
```

The tests call the app directly with an in-memory database, so they need no Arduino or open port. They cover:

- saving every reading in a message
- passing new messages on to listeners
- rejecting invalid messages without saving anything
- the CSV export, including names that contain commas and quotes
- the health check and the 404 page

GitHub Actions runs the tests on every push, along with `cargo fmt --check` and `cargo clippy`.

<!-- HARDWARE TESTS: fill in what you measured, then remove the comment markers.
### Hardware tests

| Test | Expected | Actual |
|---|---|---|
| Potentiometer at each end | 0 V and 5 V | |
| Light sensor covered, then lit | Drops, then rises | |
| Button released, then pressed | 0, then 1 | |
| Server restarted | Readings resume | |
-->

<!-- BENCHMARKS: add your results here, with the command and your computer's specs. -->

## Troubleshooting

| Problem | Likely cause |
|---|---|
| Serial Monitor prints dots forever | Wrong Wi-Fi name or password, or a 5 GHz network |
| `Can't reach the server` | The server isn't running, `SERVER_IP` is wrong, or a firewall is blocking the port |
| Server logs `status=422` | The sketch's JSON doesn't match the [message format](#message-format) |
| A sensor is stuck at its maximum | Its signal wire is in the 5V row. This happened with the light sensor while building this project: A1 was 3 rows out, so it always read 100% |
| Page says `Disconnected` | The server stopped. Restart it, then refresh the page |

Set the Serial Monitor to 115200 baud to see the Arduino's messages.

## Project structure

```text
arduino/workbench/   Arduino sketch
src/main.rs          Starts the server
src/routes.rs        Matches URLs to handlers
src/handlers/        One file per URL or group of URLs
src/models.rs        The message format
src/db.rs            Saving and loading readings
hello.html           The web page and its graphs
static/              Page styling
tests/api.rs         Tests
```

## Limitations

- There is no login or encryption, so only run it on a network you trust.
- Readings are lost while the Arduino can't reach the server.
- Graphs start empty when the page loads, as they only show new readings.
- Readings are never deleted, so the database keeps growing.

## Built with

[axum](https://github.com/tokio-rs/axum), [Tokio](https://tokio.rs), [SQLx](https://github.com/launchbadge/sqlx) and SQLite, with plain HTML and JavaScript for the page.
