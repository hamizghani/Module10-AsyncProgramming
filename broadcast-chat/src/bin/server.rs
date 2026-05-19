use std::{error::Error, net::SocketAddr};

use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::broadcast,
};
use tokio_tungstenite::{accept_async, tungstenite::Message};

const DEFAULT_SERVER_ADDR: &str = "127.0.0.1:8080";

#[derive(Deserialize)]
struct ClientChatMessage {
    sender: String,
    message: String,
}

#[derive(Serialize)]
struct ServerChatMessage {
    sender: String,
    message: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let server_addr =
        std::env::var("CHAT_ADDR").unwrap_or_else(|_| DEFAULT_SERVER_ADDR.to_string());
    let listener = TcpListener::bind(&server_addr).await?;
    let (tx, _) = broadcast::channel::<String>(100);

    println!("Broadcast chat server listening on ws://{server_addr}");

    loop {
        let (stream, peer) = listener.accept().await?;
        println!("New websocket connection: {peer}");
        tokio::spawn(handle_connection(peer, stream, tx.clone()));
    }
}

async fn handle_connection(
    peer: SocketAddr,
    stream: TcpStream,
    tx: broadcast::Sender<String>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let websocket = accept_async(stream).await?;
    let (mut sender, mut receiver) = websocket.split();
    let mut rx = tx.subscribe();

    let send_task = tokio::spawn(async move {
        while let Ok(message) = rx.recv().await {
            if sender.send(Message::Text(message.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(message) = receiver.next().await {
        let message = message?;
        if message.is_text() {
            let text = message.into_text()?;
            if !text.trim().is_empty() {
                let _ = tx.send(format_message(peer, &text));
            }
        }
    }

    println!("Connection closed: {peer}");
    send_task.abort();
    Ok(())
}

fn format_message(peer: SocketAddr, text: &str) -> String {
    if let Ok(message) = serde_json::from_str::<ClientChatMessage>(text) {
        let sender = message.sender.trim();
        let sender = if sender.is_empty() {
            "Yew client"
        } else {
            sender
        };

        return serde_json::to_string(&ServerChatMessage {
            sender: format!("{sender} at {peer}"),
            message: message.message,
        })
        .unwrap_or_else(|_| format!("{peer}: {text}"));
    }

    format!("{peer}: {text}")
}
