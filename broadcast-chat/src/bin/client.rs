use std::error::Error;

use futures_util::{SinkExt, StreamExt};
use tokio::io::{self, AsyncBufReadExt, BufReader};
use tokio_tungstenite::{connect_async, tungstenite::Message};

const DEFAULT_SERVER_URL: &str = "ws://127.0.0.1:8080";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let server_url = std::env::var("CHAT_URL").unwrap_or_else(|_| DEFAULT_SERVER_URL.to_string());
    let (websocket, _) = connect_async(&server_url).await?;
    let (mut sender, mut receiver) = websocket.split();

    println!("Connected to {server_url}");
    println!("Type a message and press Enter.");

    let receive_task = tokio::spawn(async move {
        while let Some(message) = receiver.next().await {
            match message {
                Ok(message) if message.is_text() => {
                    println!("> {}", message.into_text().unwrap_or_default());
                }
                Ok(message) if message.is_close() => break,
                Ok(_) => {}
                Err(error) => {
                    eprintln!("websocket receive error: {error}");
                    break;
                }
            }
        }
    });

    let mut lines = BufReader::new(io::stdin()).lines();
    while let Some(line) = lines.next_line().await? {
        if line.trim().eq_ignore_ascii_case("/quit") {
            break;
        }
        sender.send(Message::Text(line.into())).await?;
    }

    receive_task.abort();
    Ok(())
}
