import { Hono } from 'hono';
import type { Env } from '../types';
import { isEventEnabled, recordEvent } from '../lib/db';
import { checkRateLimit } from '../lib/rateLimit';
import { ValidationError, validateEventInput } from '../lib/validation';

function clientIp(req: Request): string {
  return req.headers.get('CF-Connecting-IP') ?? req.headers.get('X-Forwarded-For') ?? 'unknown';
}

export const eventsRoutes = new Hono<{ Bindings: Env }>();

eventsRoutes.post('/', async (c) => {
  const rl = checkRateLimit(`ev:${clientIp(c.req.raw)}`, 120, 60_000);
  if (!rl.allowed) {
    return c.json({ error: 'Too many requests' }, 429, {
      'Retry-After': String(rl.retryAfterSeconds),
    });
  }

  let body: unknown;
  try {
    body = await c.req.json();
  } catch {
    return c.json({ error: 'Invalid JSON payload' }, 400);
  }

  let input;
  try {
    input = validateEventInput(body);
  } catch (err) {
    if (err instanceof ValidationError) {
      return c.json({ error: err.message }, 400);
    }
    throw err;
  }

  const enabled = await isEventEnabled(c.env.DB, input.eventType);
  if (!enabled) {
    return c.json({ ok: true, recorded: false, reason: 'event_disabled' }, 202);
  }

  const nowIso = new Date().toISOString();
  await recordEvent(c.env.DB, {
    sessionId: input.sessionId,
    eventType: input.eventType,
    platform: input.platform,
    appVersion: input.appVersion,
    nowIso,
    isTest: input.isTest,
  });

  return c.json({ ok: true, recorded: true, createdAt: nowIso }, 201);
});
