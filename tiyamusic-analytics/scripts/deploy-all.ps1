# PowerShell deployment helper for TiyaMusic Analytics (Windows)
$ErrorActionPreference = "Stop"

Write-Host "1. Installing workspace dependencies..."
npm.cmd install

Write-Host "2. Building shared package and SDK..."
npm.cmd run build:shared
npm.cmd run build:sdk

Write-Host "3. Applying remote D1 migrations (production)..."
npm.cmd --workspace=apps/api run db:migrate:prod

Write-Host "4. Deploying Cloudflare Worker (capture the returned workers.dev URL)..."
npm.cmd --workspace=apps/api run deploy

Write-Host "5. Building Dashboard..."
npm.cmd run build:dashboard

Write-Host "Done! Deploy apps/dashboard/dist to Cloudflare Pages via: npx.cmd wrangler pages deploy apps/dashboard/dist --project-name tiyamusic-analytics"
