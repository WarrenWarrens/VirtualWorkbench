use crate::state::AppState;
use axum::{
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
};
//RecvError: the ways receiving from the channel can fail.
use tokio::sync::broadcast::error::RecvError;

//A WebSocket starts as a normal HTTP request, which then gets upgraded.
//The connection stays open so the server can send data at any time.
pub async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    //Once upgraded, handle_socket takes over the connection.
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

//Runs for as long as the browser is connected, one per browser.
async fn handle_socket(mut socket: WebSocket, state: AppState) {
    //This browser's own receiver (rx = receive).
    //Only gets readings sent after this point, not old ones.
    let mut rx = state.tx.subscribe();

    //Keeps going until a break, which ends the function and closes the connection.
    loop {
        //Waits on both at once, and runs whichever is ready first.
        tokio::select! {
            //1: A new reading from the channel.
            msg = rx.recv() => match msg {
                Ok(reading) => {
                    //Struct to JSON text, skips this reading if that fails.
                    let Ok(json) = serde_json::to_string(&reading) else { continue };
                    //Sending fails if the browser has gone, so stop.
                    if socket.send(Message::Text(json.into())).await.is_err() {
                        break;
                    }
                }
                //This browser was too slow and missed n readings, log it and carry on.
                Err(RecvError::Lagged(n)) => tracing::warn!("client lagged, skipped {n} frames"),
                //The channel is gone, no more readings will come.
                Err(RecvError::Closed) => break,
            },
            //2: Something from the browser.
            incoming = socket.recv() => match incoming {
                //Browser closed the page, disconnected, or had an error.
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                //Ignore anything else, the browser has nothing to tell us.
                _ => {}
            },
        }
    }
}
