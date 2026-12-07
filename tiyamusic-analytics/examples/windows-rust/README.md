# TiyaMusic Windows (Rust) Analytics Integration

Drop-in, non-blocking Tokio + `reqwest` client for the TiyaMusic Windows desktop app.

## Usage

```rust
// At startup (never blocks audio or UI):
let analytics = TiyaAnalytics::start(
    "https://tiyamusic-api.<YOUR_WORKERS_SUBDOMAIN>.workers.dev",
    env!("CARGO_PKG_VERSION"),
);
analytics.track_event("app_open");

// On graceful exit:
analytics.shutdown().await;
```
