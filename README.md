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
