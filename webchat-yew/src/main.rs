use std::cell::RefCell;
use std::rc::Rc;

use futures_channel::mpsc::{unbounded, UnboundedSender};
use futures_util::{SinkExt, StreamExt};
use gloo_net::websocket::{futures::WebSocket, Message};
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, InputEvent, SubmitEvent};
use yew::prelude::*;

const WS_URL: &str = "ws://127.0.0.1:8080";

#[derive(Clone, PartialEq)]
struct ChatMessage {
    text: String,
    outgoing: bool,
}

#[derive(Serialize)]
struct ClientChatMessage {
    sender: String,
    message: String,
}

#[derive(Deserialize)]
struct ServerChatMessage {
    sender: String,
    message: String,
}

#[function_component(App)]
fn app() -> Html {
    let messages = use_state(Vec::<ChatMessage>::new);
    let draft = use_state(String::new);
    let outbound = use_mut_ref(|| None::<UnboundedSender<String>>);
    let quick_messages = [
        "Halo dari Yew",
        "Rust async siap",
        "Pesan masuk jelas",
        "Port 8080 aktif",
    ];

    {
        let messages = messages.clone();
        let outbound = outbound.clone();

        use_effect_with((), move |_| {
            let messages = messages.clone();
            let outbound = outbound.clone();

            spawn_local(async move {
                match WebSocket::open(WS_URL) {
                    Ok(websocket) => {
                        let (mut writer, mut reader) = websocket.split();
                        let (tx, mut rx) = unbounded::<String>();
                        *outbound.borrow_mut() = Some(tx);

                        spawn_local(async move {
                            while let Some(text) = rx.next().await {
                                let _ = writer.send(Message::Text(text)).await;
                            }
                        });

                        while let Some(message) = reader.next().await {
                            if let Ok(Message::Text(text)) = message {
                                let text = serde_json::from_str::<ServerChatMessage>(&text)
                                    .map(|message| {
                                        format!("{}: {}", message.sender, message.message)
                                    })
                                    .unwrap_or(text);
                                let mut next = (*messages).clone();
                                next.push(ChatMessage {
                                    text,
                                    outgoing: false,
                                });
                                messages.set(next);
                            }
                        }
                    }
                    Err(error) => {
                        messages.set(vec![ChatMessage {
                            text: format!("Unable to connect to {WS_URL}: {error:?}"),
                            outgoing: false,
                        }]);
                    }
                }
            });

            || ()
        });
    }

    let oninput = {
        let draft = draft.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            draft.set(input.value());
        })
    };

    let onsubmit = {
        let draft = draft.clone();
        let messages = messages.clone();
        let outbound: Rc<RefCell<Option<UnboundedSender<String>>>> = outbound.clone();

        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();

            let text = (*draft).trim().to_string();
            if text.is_empty() {
                return;
            }

            if let Some(sender) = outbound.borrow().as_ref() {
                let payload = ClientChatMessage {
                    sender: "Yew browser".to_string(),
                    message: text.clone(),
                };
                let outbound_text =
                    serde_json::to_string(&payload).unwrap_or_else(|_| text.clone());
                let _ = sender.unbounded_send(outbound_text);
                let mut next = (*messages).clone();
                next.push(ChatMessage {
                    text,
                    outgoing: true,
                });
                messages.set(next);
                draft.set(String::new());
            }
        })
    };

    html! {
        <main class="app">
            <section class="chat">
                <header class="chat__header">
                    <div>
                        <p class="chat__eyebrow">{"Async Lounge"}</p>
                        <h1 class="chat__title">{"YewChat"}</h1>
                        <p class="chat__status">{format!("Connected through {WS_URL}")}</p>
                    </div>
                    <div class="chat__badge">{"Live on Rust"}</div>
                </header>

                <div class="chat__body">
                    <aside class="room">
                        <p class="room__label">{"Room"}</p>
                        <h2 class="room__name">{"Module 10"}</h2>
                        <div class="room__metric">
                            <span>{"Messages"}</span>
                            <strong>{messages.len()}</strong>
                        </div>
                        <div class="room__metric">
                            <span>{"Server"}</span>
                            <strong>{"8080"}</strong>
                        </div>
                        <div class="palette" aria-label="YewChat accent palette">
                            <span class="palette__swatch palette__swatch--green"></span>
                            <span class="palette__swatch palette__swatch--blue"></span>
                            <span class="palette__swatch palette__swatch--gold"></span>
                            <span class="palette__swatch palette__swatch--rose"></span>
                        </div>
                    </aside>

                    <div class="chat__messages">
                        if messages.is_empty() {
                            <div class="empty">
                                <p class="empty__title">{"Ready for the first async message"}</p>
                                <p class="empty__text">{"Open another client and start the conversation."}</p>
                            </div>
                        }

                        {for messages.iter().map(|message| {
                            let class = if message.outgoing {
                                classes!("message", "message--outgoing")
                            } else {
                                classes!("message", "message--incoming")
                            };

                            html! {
                                <p class={class}>{message.text.clone()}</p>
                            }
                        })}
                    </div>
                </div>

                <form class="composer" onsubmit={onsubmit}>
                    <div class="quickbar">
                        {for quick_messages.iter().map(|message| {
                            let draft = draft.clone();
                            let message = message.to_string();
                            let label = message.clone();
                            let onclick = Callback::from(move |_| draft.set(message.clone()));
                            html! {
                                <button class="quickbar__button" type="button" {onclick}>{label}</button>
                            }
                        })}
                    </div>
                    <div class="composer__row">
                        <input
                            class="composer__input"
                            value={(*draft).clone()}
                            {oninput}
                            placeholder="Write a message"
                        />
                        <button class="composer__button" type="submit" disabled={draft.is_empty()}>
                            {"Send"}
                        </button>
                    </div>
                </form>
            </section>
        </main>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
