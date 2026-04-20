# post-resume

## How to use it

**Terminal 1** — start the test server:
```
cargo run --bin test-server
```

**Terminal 2** — send the POST request:
```
cargo run --bin post-resume
```

The test server listens on `http://127.0.0.1:3000`, pretty-prints the incoming request headers and JSON body, then responds with `{"message":"Application received","status":"ok"}`.

`main.rs` now reads the `POST_URL` env var, defaulting to `http://127.0.0.1:3000/apply_by_api`. When you want to hit a real endpoint later, just set `POST_URL`:
```
POST_URL=https://real-api.com/apply cargo run --bin post-resume
```
