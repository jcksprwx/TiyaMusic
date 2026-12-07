# TiyaMusic Web (TypeScript) Analytics Integration

Uses `@tiyamusic/analytics-sdk` for `https://tiyamusic.pages.dev` or any web client.

- Automatically generates a cryptographically random `sessionId`.
- Sends heartbeats every 30 seconds.
- Automatically ends the session on `pagehide` using `navigator.sendBeacon`.
- Retries transient failures with exponential backoff and never throws into app code.
