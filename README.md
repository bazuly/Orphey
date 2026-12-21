# Orphey

A desktop HTTP client: collections of requests, send, and a load test in one window.

Учебная документация по вкладкам запроса лежит в [`docs/README.md`](docs/README.md).

You need Rust and Node.js.

## Run

Live UI, reloads when you change the frontend:

```sh
cargo install tauri-cli --version "^2"
cd ui && npm install
cd ../src-tauri && cargo tauri dev
```

Plain launch. The UI comes from `ui/dist`, and that folder is not in git, so build it first:

```sh
cd ui && npm install && npm run build
cd .. && cargo run -p orphey-desktop
```

The repo root is a library. It has no binary of its own. `cargo run` without `-p orphey-desktop` opens nothing.

## Use

Requests live in collections. A collection can have a baseUrl. It is used only when the address line has no `://`.

A load test repeats one request. Profiles: a fixed number of requests in parallel, a gradual ramp, a short spike, and a peak (up, hold, down). While it runs you see how many requests went out, how many succeeded, and how many are still in flight. You can stop it. A normal Send still works during the test. The test itself is not saved to history.

Collections and request history are stored in SQLite on your local machine.
