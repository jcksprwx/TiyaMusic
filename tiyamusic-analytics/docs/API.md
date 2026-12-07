# TiyaMusic Analytics REST API Documentation

Base URL (after Wrangler deployment): `https://tiyamusic-api.<YOUR_WORKERS_SUBDOMAIN>.workers.dev`

## Public Application Endpoints

### `POST /api/v1/session/register`
Registers a new anonymous session (or refreshes an existing `sessionId` without creating duplicates).
- **Body:** `{ "sessionId"?: string, "platform": "windows" | "android" | "web", "appVersion": string, "isTest"?: boolean }`
- **Response (`201` / `200`):** `{ "sessionId": string, "duplicate": boolean, "heartbeatIntervalSeconds": 30, "sessionTimeoutSeconds": 90, "registeredAt": string }`

### `POST /api/v1/session/heartbeat`
Updates `last_seen_at` in the `LiveSessionHub` Durable Object and D1.
- **Body:** `{ "sessionId": string, "platform"?: "windows" | "android" | "web", "appVersion"?: string }`
- **Response (`200`):** `{ "ok": true, "lastSeenAt": string }` (`404` if expired/unknown)

### `POST /api/v1/session/end`
Gracefully terminates an active session.
- **Body:** `{ "sessionId": string }`
- **Response (`200`):** `{ "ok": true, "endedAt": string }`

### `POST /api/v1/events`
Records an allowlisted anonymous event (`app_open`, `app_close`, `search_used`, `playlist_created`, `download_started`, `download_completed`, `settings_opened`).
- **Body:** `{ "sessionId": string, "eventType": EventType, "platform": "windows" | "android" | "web", "appVersion": string, "isTest"?: boolean }`
- **Response (`201`):** `{ "ok": true, "recorded": true, "createdAt": string }`

## Public Statistics Endpoints

- `GET /api/stats/live` -> `{ "online": number, "windows": number, "android": number, "web": number, "pc": number, "browser": number, "updatedAt": number }`
- `GET /api/stats/overview` -> Total sessions, online users, sessions today, DAU, MAU
- `GET /api/stats/platforms` -> Platform counts, percentages, and live counts
- `GET /api/stats/daily?days=30` -> Daily activity for up to 90 days
- `GET /api/stats/monthly?months=12` -> Monthly activity for up to 24 months
- `GET /api/stats/versions` -> Application version distribution
- `GET /api/stats/events` -> Aggregated event statistics
- `GET /api/stats/health` -> API, D1, Durable Object status, last aggregation time, recent errors

## Admin Endpoints (Authenticated)

- `POST /api/admin/login` -> Sets `HttpOnly` signed session cookie and returns `csrfToken`
- `POST /api/admin/logout` -> Clears session cookie (requires `X-CSRF-Token`)
- `GET /api/admin/me` -> Validates session cookie and returns `csrfToken`
- `GET /api/admin/overview`
- `GET /api/admin/sessions?page=1&pageSize=25&platform=windows`
- `GET /api/admin/analytics?days=30&months=12`
- `GET /api/admin/platforms`
- `GET /api/admin/versions`
- `GET /api/admin/events`
- `PUT /api/admin/settings/events` -> Toggle individual event categories (requires `X-CSRF-Token`)
- `POST /api/admin/aggregate` -> Trigger immediate D1 daily rollup (requires `X-CSRF-Token`)
