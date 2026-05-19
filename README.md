# Module 10 - Asynchronous Programming

This repository contains the experiments from Module 10:

- Tutorial 1: Timer
- Tutorial 2: Broadcast Chat
- Tutorial 3: WebChat using Yew
- Bonus: Rust websocket server for YewChat

## Tutorial 1: Timer

### Experiment 1.1: Original timer from the book

Run:

```powershell
cargo run -p timer
```

Observed result:

```text
Hamiz's Computer: howdy!
Hamiz's Computer: done!
```

The program starts an executor and uses a spawner to queue an asynchronous task. Inside that task, `TimerFuture` waits for two seconds before waking the task again. The executor polls the future, parks it while the timer is pending, and resumes it after the background timer thread calls the stored waker. Because the spawner is dropped before `executor.run()`, the executor can stop once all queued work is finished. This is the original timer pattern from the Rust async book with the printed signature changed to my own.

### Experiment 1.2: Understanding how it works

Observed result:

```text
Hamiz's Computer: hey hey
Hamiz's Computer: howdy!
Hamiz's Computer: done!
```

The sentence after `spawner.spawn(...)` is printed first because `spawn` only queues the asynchronous task; it does not immediately run the task body. The main thread continues executing until it reaches `executor.run()`. Only then does the executor receive the queued task, poll it, and print `howdy!`. The timer returns `Poll::Pending`, so the executor stores the task again and waits until the timer thread wakes it. After two seconds, the waker places the task back in the queue and the executor polls it to completion, producing `done!`. This shows that the spawner schedules work while the executor is responsible for actually driving that work forward.

### Experiment 1.3: Multiple Spawn and removing drop

Observed result with three spawned tasks and `drop(spawner)` enabled:

```text
Hamiz's Computer: hey hey
Hamiz's Computer: howdy from task 1!
Hamiz's Computer: howdy from task 2!
Hamiz's Computer: howdy from task 3!
Hamiz's Computer: task 3 done!
Hamiz's Computer: task 1 done!
Hamiz's Computer: task 2 done!
```

Spawning creates independent tasks and places each one into the executor's ready queue. The executor polls them one by one until each task reaches the timer and returns `Poll::Pending`. Each timer has its own background thread and waker, so the shortest timer wakes first even though it was spawned last. The spawner exists to send tasks into the queue, while the executor exists to receive queued tasks and poll their futures until completion. The `drop(spawner)` call is important because it closes the original sending side of the queue after no more tasks will be submitted. If `drop(spawner)` is removed, the executor finishes the visible work but keeps waiting for more tasks because the channel is still open, so the program appears to hang instead of exiting. The correlation is that the spawner feeds work, the executor runs work, and dropping the final unused spawner lets the executor know the workflow is complete.

## Tutorial 2: Broadcast Chat

### Experiment 2.1: Original code, and how it run

Run one server:

```powershell
cargo run -p broadcast-chat --bin server
```

Run three clients in three different terminals:

```powershell
cargo run -p broadcast-chat --bin client
```

Observed terminal session:

```text
Server: Broadcast chat server listening on ws://127.0.0.1:2000
Server: New websocket connection: 127.0.0.1:61201
Server: New websocket connection: 127.0.0.1:61202
Server: New websocket connection: 127.0.0.1:61203
Client 1 typed: hello from client 1
Client 2 displayed: > hello from client 1
Client 3 displayed: > hello from client 1
```

The server binds a TCP listener, upgrades each accepted connection into a websocket connection, and creates one task per connected client. Every client has a receiving half and a sending half. When a client types text, the client sends it as a websocket text frame to the server. The server puts that text into a Tokio broadcast channel, and every connected websocket task receives the broadcast and forwards it back to its client. This is why a message typed in one terminal appears in the other connected client terminals too.

### Experiment 2.2: Modifying port

The websocket port was changed from `2000` to `8080`. The server-side value is defined in `broadcast-chat/src/bin/server.rs` as `SERVER_ADDR`, and the client-side websocket URL is defined in `broadcast-chat/src/bin/client.rs` as `SERVER_URL`. Both sides need to be modified because websocket communication is a connection between a listener and a connector. If the server listens on `127.0.0.1:8080` but the client still connects to `ws://127.0.0.1:2000`, the client will fail to connect. The protocol is still the same websocket protocol because the client URL uses the `ws://` scheme, and the server still upgrades TCP connections using `accept_async`. After the change, the server prints `Broadcast chat server listening on ws://127.0.0.1:8080`, and clients connect through `ws://127.0.0.1:8080`.

### Experiment 2.3: Small changes, add IP and Port

Observed terminal session after the change:

```text
Client 1 typed: async hello
Client 2 displayed: > 127.0.0.1:61201: async hello
Client 3 displayed: > 127.0.0.1:61201: async hello
```

I changed the server in `broadcast-chat/src/bin/server.rs` so it broadcasts `format!("{peer}: {text}")` instead of only the raw text. This is the right place to make the change because the server receives the `SocketAddr` from `listener.accept()`, so it knows the IP address and port of the sender. If the client added this information by itself, it could be incomplete or untrusted because the client normally does not know the exact socket address seen by the server. With the change, every other client can see which connection sent each message. The websocket protocol did not change; only the text payload carried inside the websocket message changed.

## Tutorial 3: WebChat using Yew

### Experiment 3.1: Original code

Run the websocket server:

```powershell
cargo run -p broadcast-chat --bin server
```

Run the Yew client:

```powershell
cd webchat-yew
trunk serve --open
```

Observed browser session:

```text
The page opens with the YewChat title, a websocket status line, a message history area, and a composer.
When a message is submitted from the browser, it is sent to ws://127.0.0.1:8080.
Other connected console clients display the message with the sender IP and port.
Messages sent by console clients appear in the browser message list.
```

The Yew client uses `gloo_net::websocket` to open a websocket connection from the browser to the chat server. The websocket is split into a writer and reader so sending and receiving can happen independently. Submitted browser messages are sent through an internal asynchronous channel to the websocket writer. Incoming websocket text frames are appended to the Yew state, and Yew re-renders the message list. This is a better fit for asynchronous programming than a synchronous loop because browser chat needs to react to user input and incoming network messages without blocking the page.

### Experiment 3.2: Be Creative!

Creative changes added:

```text
The browser client now has an Async Lounge identity, a Module 10 room panel, a live message counter, server port display, color swatches, an empty state, and quick message buttons.
```

I changed the Yew client because Tutorial 3 is about making chat usable from a browser, so the interface should feel more like a real webchat than a plain terminal window. The room panel makes the current experiment context visible without changing the websocket protocol. The message counter is derived from Yew state, so it updates automatically whenever incoming or outgoing messages are pushed into the message list. The quick message buttons are a small creative addition that still exercises the same asynchronous send path because they only fill the composer and the submit handler still sends through the websocket channel. I also updated the responsive CSS so the room panel stacks above the chat on smaller screens. The application still connects to the same `ws://127.0.0.1:8080` server, so the creativity is in the client experience rather than a new backend requirement.

### Bonus: Rust Websocket server for YewChat!

The Rust server in `broadcast-chat` now accepts both plain console text and JSON text from the Yew browser client. The Yew client sends JSON shaped like:

```json
{"sender":"Yew browser","message":"Halo dari Yew"}
```

The Rust server deserializes that text, attaches the real websocket peer address, and broadcasts JSON shaped like:

```json
{"sender":"Yew browser at 127.0.0.1:61201","message":"Halo dari Yew"}
```

This works because websocket messages are still text frames. JSON is only the structure inside the text payload, so the Rust server does not need a different websocket protocol to serve the Yew client. The browser deserializes JSON replies and renders them as readable chat messages, while console clients can still send simple text and receive a prefixed string. I consider this a successful change because one Rust server can now support both the console experiment from Tutorial 2 and the browser chat from Tutorial 3. I prefer the Rust server version because it keeps the async stack consistent with the rest of the module, gives strong typing through `serde`, and makes the message format explicit in code. The JavaScript server is convenient for quick browser demos, but the Rust version is more aligned with the learning goal of this module.

The default port remains `8080` as required. For local testing only, the native console server and client also accept `CHAT_ADDR` and `CHAT_URL` environment overrides when another application is already using port `8080`.
