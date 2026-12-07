import { Hono } from 'hono';
import type { Env } from '../types';
import { generateSessionId } from '../lib/crypto';
import {
  insertOrTouchSession,
  markSessionEnded,
  updateSessionHeartbeat,
} from '../lib/db';
import { checkRateLimit } from '../lib/rateLimit';
import {
  ValidationError,
  validateEndInput,
  validateHeartbeatInput,
  validateRegisterInput,
} from '../lib/validation';

export function getLiveHubStub(env: Env): DurableObjectStub {
  const id = env.LIVE_SESSIONS.idFromName('global-live-hub');
  return env.LIVE_SESSIONS.get(id);
}

function clientIp(req: Request): string {
  return req.headers.get('CF-Connecting-IP') ?? req.headers.get('X-Forwarded-For') ?? 'unknown';
}

export const sessionRoutes = new Hono<{ Bindings: Env }>();

sessionRoutes.post('/register', async (c) => {
  const rl = checkRateLimit(`reg:${clientIp(c.req.raw)}`, 60, 60_000);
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
    input = validateRegisterInput(body);
  } catch (err) {
    if (err instanceof ValidationError) {
      return c.json({ error: err.message }, 400);
    }
    throw err;
  }

  const sessionId = input.sessionId ?? generateSessionId();
  const nowIso = new Date().toISOString();
  const stub = getLiveHubStub(c.env);

  const doResp = await stub.fetch('https://live-hub/register', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      sessionId,
      platform: input.platform,
      appVersion: input.appVersion,
      isTest: input.isTest,
    }),
  });
  if (!doResp.ok) {
    return c.json({ error: 'Failed to register live session' }, 502);
  }
  const doJson = (await doResp.json()) as { duplicate: boolean };

  await insertOrTouchSession(c.env.DB, {
    sessionId,
    platform: input.platform,
    appVersion: input.appVersion,
    nowIso,
    isTest: input.isTest,
  });

  const heartbeatIntervalSeconds = Number(c.env.HEARTBEAT_INTERVAL_SECONDS) || 30;
  const sessionTimeoutSeconds = Number(c.env.SESSION_TIMEOUT_SECONDS) || 90;

  return c.json(
    {
      sessionId,
      duplicate: doJson.duplicate,
      heartbeatIntervalSeconds,
      sessionTimeoutSeconds,
      registeredAt: nowIso,
    },
    doJson.duplicate ? 200 : 201
  );
});

sessionRoutes.post('/heartbeat', async (c) => {
  const rl = checkRateLimit(`hb:${clientIp(c.req.raw)}`, 180, 60_000);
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
    input = validateHeartbeatInput(body);
  } catch (err) {
    if (err instanceof ValidationError) {
      return c.json({ error: err.message }, 400);
    }
    throw err;
  }

  const nowIso = new Date().toISOString();
  const stub = getLiveHubStub(c.env);
  const doResp = await stub.fetch('https://live-hub/heartbeat', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(input),
  });

  if (doResp.status === 404) {
    return c.json({ error: 'Session not found or expired' }, 404);
  }
  if (!doResp.ok) {
    return c.json({ error: 'Failed to update heartbeat' }, 502);
  }

  await updateSessionHeartbeat(c.env.DB, {
    sessionId: input.sessionId,
    nowIso,
    appVersion: input.appVersion,
  });

  return c.json({ ok: true, lastSeenAt: nowIso });
});

sessionRoutes.post('/end', async (c) => {
  let body: unknown;
  try {
    body = await c.req.json();
  } catch {
    return c.json({ error: 'Invalid JSON payload' }, 400);
  }

  let input;
  try {
    input = validateEndInput(body);
  } catch (err) {
    if (err instanceof ValidationError) {
      return c.json({ error: err.message }, 400);
    }
    throw err;
  }

  const nowIso = new Date().toISOString();
  const stub = getLiveHubStub(c.env);
  await stub.fetch('https://live-hub/end', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ sessionId: input.sessionId }),
  });

  await markSessionEnded(c.env.DB, input.sessionId, nowIso);

  return c.json({ ok: true, endedAt: nowIso });
});
