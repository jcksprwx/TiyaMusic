import { Hono, type Context } from 'hono';
import { getCookie, setCookie, deleteCookie } from 'hono/cookie';
import { isValidEventType, isValidPlatform } from '@tiyamusic/analytics-shared';
import type { AdminSessionClaims, Env } from '../types';
import {
  constantTimeEqual,
  generateRandomHex,
  signAdminCookie,
  verifyAdminCookie,
  verifyPassword,
} from '../lib/crypto';
import {
  getDailyActivity,
  getEventStats,
  getMonthlyActivity,
  getOverviewCounts,
  getPlatformDistribution,
  getVersionDistribution,
  listPaginatedSessions,
  setEventEnabled,
} from '../lib/db';
import { runScheduledAggregation } from '../lib/cron';
import { checkRateLimit } from '../lib/rateLimit';
import { fetchLiveStats } from './stats';
import { getLiveHubStub } from './session';

const COOKIE_NAME = 'tiya_admin_session';
const SESSION_TTL_MS = 12 * 60 * 60 * 1000; // 12 hours
const encoder = new TextEncoder();

function clientIp(req: Request): string {
  return req.headers.get('CF-Connecting-IP') ?? req.headers.get('X-Forwarded-For') ?? 'unknown';
}

function isProd(env: Env): boolean {
  return env.ENVIRONMENT === 'production';
}

async function authenticateAdmin(c: Context<{ Bindings: Env }>): Promise<AdminSessionClaims | null> {
  // Optional Cloudflare Access enforcement
  if (c.env.CF_ACCESS_ENABLED === 'true') {
    const jwt = c.req.header('CF-Access-Jwt-Assertion');
    const email = c.req.header('CF-Access-Authenticated-User-Email');
    if (!jwt || !email) {
      return null;
    }
  }

  const secret = c.env.SESSION_SECRET;
  if (!secret || secret.length < 16) {
    return null;
  }

  const token = getCookie(c, COOKIE_NAME);
  if (!token) return null;

  return verifyAdminCookie(token, secret);
}

function requireCsrf(c: Context<{ Bindings: Env }>, claims: AdminSessionClaims): boolean {
  const headerToken = c.req.header('X-CSRF-Token');
  if (!headerToken) return false;
  return constantTimeEqual(encoder.encode(headerToken), encoder.encode(claims.csrf));
}

export const adminRoutes = new Hono<{ Bindings: Env }>();

adminRoutes.post('/login', async (c) => {
  const rl = checkRateLimit(`admin-login:${clientIp(c.req.raw)}`, 5, 15 * 60_000);
  if (!rl.allowed) {
    return c.json({ error: 'Too many login attempts. Try again later.' }, 429, {
      'Retry-After': String(rl.retryAfterSeconds),
    });
  }

  const expectedUser = c.env.ADMIN_USERNAME;
  const expectedHash = c.env.ADMIN_PASSWORD_HASH;
  const sessionSecret = c.env.SESSION_SECRET;

  if (!expectedUser || !expectedHash || !sessionSecret) {
    return c.json({ error: 'Administrator credentials are not configured on the server.' }, 503);
  }

  let body: unknown;
  try {
    body = await c.req.json();
  } catch {
    return c.json({ error: 'Invalid JSON payload' }, 400);
  }

  if (!body || typeof body !== 'object') {
    return c.json({ error: 'Username and password are required.' }, 400);
  }
  const { username, password } = body as { username?: unknown; password?: unknown };
  if (typeof username !== 'string' || typeof password !== 'string') {
    return c.json({ error: 'Username and password are required.' }, 400);
  }

  const userOk = constantTimeEqual(encoder.encode(username), encoder.encode(expectedUser));
  const passOk = await verifyPassword(password, expectedHash);
  if (!userOk || !passOk) {
    return c.json({ error: 'Invalid credentials' }, 401);
  }

  const now = Date.now();
  const csrf = generateRandomHex(24);
  const claims: AdminSessionClaims = {
    sub: expectedUser,
    csrf,
    iat: now,
    exp: now + SESSION_TTL_MS,
  };

  const token = await signAdminCookie(claims, sessionSecret);
  setCookie(c, COOKIE_NAME, token, {
    httpOnly: true,
    secure: isProd(c.env),
    sameSite: isProd(c.env) ? 'None' : 'Lax',
    path: '/',
    maxAge: Math.floor(SESSION_TTL_MS / 1000),
  });

  return c.json({
    authenticated: true,
    username: expectedUser,
    csrfToken: csrf,
    expiresAt: claims.exp,
  });
});

adminRoutes.post('/logout', async (c) => {
  const claims = await authenticateAdmin(c);
  if (claims && !requireCsrf(c, claims)) {
    return c.json({ error: 'Invalid CSRF token' }, 403);
  }
  deleteCookie(c, COOKIE_NAME, {
    path: '/',
    httpOnly: true,
    secure: isProd(c.env),
    sameSite: isProd(c.env) ? 'None' : 'Lax',
  });
  return c.json({ ok: true });
});

adminRoutes.get('/me', async (c) => {
  const claims = await authenticateAdmin(c);
  if (!claims) {
    return c.json({ authenticated: false }, 401);
  }
  return c.json({
    authenticated: true,
    username: claims.sub,
    csrfToken: claims.csrf,
    expiresAt: claims.exp,
  });
});

// Protect all administrative analytics endpoints below
adminRoutes.use('/*', async (c, next) => {
  if (c.req.path.endsWith('/login') || c.req.path.endsWith('/logout') || c.req.path.endsWith('/me')) {
    return next();
  }
  const claims = await authenticateAdmin(c);
  if (!claims) {
    return c.json({ error: 'Unauthorized' }, 401);
  }
  if (c.req.method !== 'GET' && c.req.method !== 'HEAD' && !requireCsrf(c, claims)) {
    return c.json({ error: 'Invalid CSRF token' }, 403);
  }
  return next();
});

adminRoutes.get('/overview', async (c) => {
  const [live, counts] = await Promise.all([
    fetchLiveStats(c.env),
    getOverviewCounts(c.env.DB),
  ]);
  return c.json({
    totalSessions: counts.totalSessions,
    onlineUsers: live.online,
    windowsUsers: live.windows,
    androidUsers: live.android,
    webUsers: live.web,
    sessionsToday: counts.sessionsToday,
    dailyActiveUsers: counts.dailyActiveUsers,
    monthlyActiveUsers: counts.monthlyActiveUsers,
    updatedAt: live.updatedAt,
  });
});

adminRoutes.get('/sessions', async (c) => {
  const page = Math.max(1, Number(c.req.query('page') ?? 1) || 1);
  const pageSize = Math.min(100, Math.max(1, Number(c.req.query('pageSize') ?? 25) || 25));
  const rawPlatform = c.req.query('platform');
  const platform = rawPlatform && isValidPlatform(rawPlatform) ? rawPlatform : undefined;

  const [paginated, liveHubResp] = await Promise.all([
    listPaginatedSessions(c.env.DB, page, pageSize, platform),
    getLiveHubStub(c.env).fetch('https://live-hub/sessions'),
  ]);
  const liveBody = liveHubResp.ok
    ? ((await liveHubResp.json()) as { sessions: unknown[]; updatedAt: number })
    : { sessions: [], updatedAt: Date.now() };

  return c.json({
    ...paginated,
    liveSessions: liveBody.sessions,
    updatedAt: liveBody.updatedAt,
  });
});

adminRoutes.get('/analytics', async (c) => {
  const days = Math.min(90, Math.max(1, Number(c.req.query('days') ?? 30) || 30));
  const months = Math.min(24, Math.max(1, Number(c.req.query('months') ?? 12) || 12));
  const [daily, monthly] = await Promise.all([
    getDailyActivity(c.env.DB, days),
    getMonthlyActivity(c.env.DB, months),
  ]);
  return c.json({ daily, monthly });
});

adminRoutes.get('/platforms', async (c) => {
  const live = await fetchLiveStats(c.env);
  const platforms = await getPlatformDistribution(c.env.DB, {
    windows: live.windows,
    android: live.android,
    web: live.web,
  });
  return c.json({ platforms, updatedAt: live.updatedAt });
});

adminRoutes.get('/versions', async (c) => {
  const versions = await getVersionDistribution(c.env.DB);
  return c.json({ versions });
});

adminRoutes.get('/events', async (c) => {
  const events = await getEventStats(c.env.DB);
  return c.json({ events });
});

adminRoutes.put('/settings/events', async (c) => {
  let body: unknown;
  try {
    body = await c.req.json();
  } catch {
    return c.json({ error: 'Invalid JSON payload' }, 400);
  }
  if (!body || typeof body !== 'object') {
    return c.json({ error: 'Invalid body' }, 400);
  }
  const { eventType, enabled } = body as { eventType?: unknown; enabled?: unknown };
  if (!isValidEventType(eventType) || typeof enabled !== 'boolean') {
    return c.json({ error: 'Must provide valid eventType and boolean enabled.' }, 400);
  }

  await setEventEnabled(c.env.DB, eventType, enabled, new Date().toISOString());
  const events = await getEventStats(c.env.DB);
  return c.json({ ok: true, events });
});

adminRoutes.post('/aggregate', async (c) => {
  await runScheduledAggregation(c.env);
  return c.json({ ok: true, aggregatedAt: new Date().toISOString() });
});
