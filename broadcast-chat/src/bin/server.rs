use std::{error::Error, net::SocketAddr};

use futures_util::{SinkExt, StreamExt};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::broadcast,
};
use tokio_tungstenite::{accept_async, tungstenite::Message};

const SERVER_ADDR: &str = "127.0.0.1:8080";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind(SERVER_ADDR).await?;
    let (tx, _) = broadcast::channel::<String>(100);

    println!("Broadcast chat server listening on ws://{SERVER_ADDR}");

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
                let _ = tx.send(format!("{peer}: {text}"));
            }
        }
    }

    println!("Connection closed: {peer}");
    send_task.abort();
    Ok(())
}
