# TiyaMusic Analytics

Production-ready, privacy-first, cross-platform analytics platform for **TiyaMusic** (Windows Desktop, Android, and Web), built on **Cloudflare Workers**, **Hono**, **Durable Objects**, **D1 (SQLite)**, **Cron Triggers**, and **React + Vite + Tailwind CSS**.

## Architecture

- **API (`apps/api`)**: Hono REST API on Cloudflare Workers with strict validation, rate limiting, CORS, PBKDF2-SHA256 admin authentication, `HttpOnly` HMAC-signed cookies, CSRF protection, and scheduled Cron rollups.
- **Live Session Engine (`apps/api/src/durable/LiveSessionHub.ts`)**: Durable Object tracking active sessions with automatic 90-second heartbeat expiry and alarm cleanup.
- **Database (`apps/api/migrations/0001_init.sql`)**: Cloudflare D1 schema for `sessions`, `daily_statistics`, `events`, `app_versions`, `event_settings`, and `analytics_meta`.
- **Dashboard (`apps/dashboard`)**: Private React + TypeScript + Tailwind + Recharts admin dashboard with dark/light mode and 10-second visibility-aware live polling.
- **Client SDK & Examples (`sdk/`, `examples/`)**: Reusable TypeScript SDK plus Windows (Rust), Android (Kotlin), and Web (TypeScript) integration examples.

See [docs/DEPLOYMENT.md](./docs/DEPLOYMENT.md) for step-by-step Cloudflare setup and [docs/API.md](./docs/API.md) for the full API reference.
