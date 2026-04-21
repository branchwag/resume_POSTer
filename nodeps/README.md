# post-resume-nodeps

Same behavior as the parent `post-resume` project, but with **zero Cargo dependencies** — only the Rust standard library. The HTTP client, JSON serialization, and JSON pretty-printing are written by hand.

Trade-offs vs. the original:
- `http://` only — no TLS, so `https://` URLs are rejected.
- Single POST per run, `Connection: close`, reads the whole response into memory.
- Synchronous (no `tokio`).
- JSON encoding/decoding is intentionally minimal — good enough for this payload, not a general-purpose library.

## How to use it

From this `nodeps/` directory:

**Terminal 1** — start the test server:
```
cargo run --bin test-server
```

**Terminal 2** — send the POST request:
```
cargo run --bin post-resume
```

Override the target URL with `POST_URL`:
```
POST_URL=http://real-api.com/apply cargo run --bin post-resume
```
