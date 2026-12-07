#!/usr/bin/env bash
set -euo pipefail

echo "1. Installing workspace dependencies..."
npm install

echo "2. Building shared package and SDK..."
npm run build:shared
npm run build:sdk

echo "3. Applying remote D1 migrations (production)..."
npm --workspace=apps/api run db:migrate:prod

echo "4. Deploying Cloudflare Worker (note the returned workers.dev URL)..."
npm --workspace=apps/api run deploy

echo "5. Building Dashboard..."
npm run build:dashboard

echo "Done! Deploy apps/dashboard/dist to Cloudflare Pages via:"
echo "  npx wrangler pages deploy apps/dashboard/dist --project-name tiyamusic-analytics"
