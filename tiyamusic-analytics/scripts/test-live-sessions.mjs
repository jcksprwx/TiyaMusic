#!/usr/bin/env node
/**
 * Generates temporary test sessions (marked `isTest: true` so production analytics
 * are never contaminated), verifies `/api/stats/live?includeTest=1`, and cleans them up.
 *
 * Usage: node scripts/test-live-sessions.mjs https://tiyamusic-api.<SUBDOMAIN>.workers.dev
 */
import { randomUUID } from 'node:crypto';

const baseUrl = (process.argv[2] ?? 'http://127.0.0.1:8787').replace(/\/+$/, '');
const testSessions = [
  { sessionId: `test-win-${randomUUID()}`, platform: 'windows', appVersion: '1.3.3' },
  { sessionId: `test-and-${randomUUID()}`, platform: 'android', appVersion: '1.3.3' },
  { sessionId: `test-web-${randomUUID()}`, platform: 'web', appVersion: '1.0.0' },
];

console.log(`Testing live sessions against ${baseUrl} ...`);

for (const s of testSessions) {
  const res = await fetch(`${baseUrl}/api/v1/session/register`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ ...s, isTest: true }),
  });
  if (!res.ok) {
    throw new Error(`Register failed for ${s.platform}: ${res.status} ${await res.text()}`);
  }
}

const liveWithTest = await fetch(`${baseUrl}/api/stats/live?includeTest=1`).then((r) => r.json());
console.log('Live stats (including test sessions):', liveWithTest);

const liveProd = await fetch(`${baseUrl}/api/stats/live`).then((r) => r.json());
console.log('Live stats (production only, uncontaminated):', liveProd);

for (const s of testSessions) {
  await fetch(`${baseUrl}/api/v1/session/end`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ sessionId: s.sessionId }),
  });
}

console.log('Temporary test sessions cleaned up.');
