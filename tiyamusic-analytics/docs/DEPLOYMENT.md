# TiyaMusic Analytics — Cloudflare Deployment Guide

## 1. Prerequisites
1. Install **Node.js LTS** (v20+).
2. Install dependencies from `tiyamusic-analytics/`:
   ```bash
   npm install
   ```
3. Install or use Wrangler CLI (`npx wrangler --version`).
4. Authenticate with Cloudflare:
   ```bash
   npx wrangler login
   ```

## 2. Create the D1 Database
```bash
cd apps/api
npx wrangler d1 create tiyamusic-analytics-db
```
Copy the printed `database_id` into `apps/api/wrangler.jsonc` (replacing `<YOUR_D1_DATABASE_ID>` and `<YOUR_PRODUCTION_D1_DATABASE_ID>`).

## 3. Apply Database Migrations
```bash
# Local dev D1
npx wrangler d1 migrations apply tiyamusic-analytics-db --local
# Production D1
npx wrangler d1 migrations apply tiyamusic-analytics-db --remote --env production
```

## 4. Configure Secrets
Generate a PBKDF2-SHA256 password hash and a 64-char session secret:
```bash
node scripts/hash-password.mjs "YourStrongAdminPassword!"
node -e "console.log(require('crypto').randomBytes(32).toString('hex'))"
```
Set them as Worker secrets:
```bash
cd apps/api
npx wrangler secret put ADMIN_USERNAME --env production
npx wrangler secret put ADMIN_PASSWORD_HASH --env production
npx wrangler secret put SESSION_SECRET --env production
```

## 5. Deploy the Worker (with Durable Objects & Cron Triggers)
```bash
cd apps/api
npx wrangler deploy --env production
```
Record the actual `https://tiyamusic-api.<YOUR_WORKERS_SUBDOMAIN>.workers.dev` URL printed by Wrangler.

## 6. Deploy the Dashboard to Cloudflare Pages
1. Build the dashboard with your deployed Worker URL:
   ```bash
   VITE_API_BASE_URL=https://tiyamusic-api.<YOUR_WORKERS_SUBDOMAIN>.workers.dev npm run build:dashboard
   ```
2. Deploy to Cloudflare Pages:
   ```bash
   npx wrangler pages deploy apps/dashboard/dist --project-name tiyamusic-analytics
   ```
3. Add your Pages URL (`https://tiyamusic-analytics.pages.dev`) to `ALLOWED_ORIGINS` in `apps/api/wrangler.jsonc` and redeploy the Worker.

## 7. Verify Endpoints & Clients
```bash
curl https://tiyamusic-api.<YOUR_WORKERS_SUBDOMAIN>.workers.dev/api/stats/health
node scripts/test-live-sessions.mjs https://tiyamusic-api.<YOUR_WORKERS_SUBDOMAIN>.workers.dev
```
Then connect the Windows (Rust), Android (Kotlin), and Web (TypeScript) clients using the examples in `examples/`.
