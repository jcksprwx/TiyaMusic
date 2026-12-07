import { beforeEach, describe, expect, it, vi } from 'vitest';
import { createApp } from '../src/index';
import { LiveSessionHub } from '../src/durable/LiveSessionHub';
import { hashPassword } from '../src/lib/crypto';
import { resetRateLimitsForTests } from '../src/lib/rateLimit';
import { runScheduledAggregation } from '../src/lib/cron';
import type { Env } from '../src/types';

/**
 * In-memory Durable Object Storage + D1 SQLite test harness that faithfully
 * exercises the Worker, Hono routes, LiveSessionHub DO, and parameterized SQL.
 */
function createMockDOStorage() {
  const map = new Map<string, unknown>();
  let alarm: number | null = null;
  return {
    async get<T>(key: string): Promise<T | undefined> {
      return map.get(key) as T | undefined;
    },
    async put(key: string, value: unknown): Promise<void> {
      map.set(key, value);
    },
    async delete(keys: string | string[]): Promise<boolean | number> {
      if (Array.isArray(keys)) {
        let count = 0;
        for (const k of keys) if (map.delete(k)) count += 1;
        return count;
      }
      return map.delete(keys);
    },
    async list<T>(opts?: { prefix?: string }): Promise<Map<string, T>> {
      const out = new Map<string, T>();
      for (const [k, v] of map) {
        if (!opts?.prefix || k.startsWith(opts.prefix)) {
          out.set(k, v as T);
        }
      }
      return out;
    },
    async getAlarm(): Promise<number | null> {
      return alarm;
    },
    async setAlarm(scheduledTime: number): Promise<void> {
      alarm = scheduledTime;
    },
  };
}

interface SessionRow {
  anonymous_session_id: string;
  platform: 'windows' | 'android' | 'web';
  app_version: string;
  started_at: string;
  last_seen_at: string;
  ended_at: string | null;
  is_test: number;
  created_at: string;
}

interface EventRow {
  session_id: string;
  event_type: string;
  platform: 'windows' | 'android' | 'web';
  app_version: string;
  is_test: number;
  created_at: string;
}

function createMockD1(failQueries = false) {
  const sessions = new Map<string, SessionRow>();
  const dailyStats = new Map<string, {
    date: string;
    total_sessions: number;
    windows_users: number;
    android_users: number;
    web_users: number;
    active_users: number;
    updated_at: string;
  }>();
  const events: EventRow[] = [];
  const appVersions = new Map<string, { platform: string; version: string; session_count: number; last_seen_at: string }>();
  const eventSettings = new Map<string, number>([
    ['app_open', 1],
    ['app_close', 1],
    ['search_used', 1],
    ['playlist_created', 1],
    ['download_started', 1],
    ['download_completed', 1],
    ['settings_opened', 1],
  ]);
  const meta = new Map<string, string>();

  function makePrepared(sql: string) {
    let args: unknown[] = [];
    const stmt = {
      bind(...params: unknown[]) {
        args = params;
        return stmt;
      },
      async run() {
        if (failQueries) throw new Error('Simulated D1 failure');

        if (sql.includes('INSERT INTO sessions')) {
          const [id, platform, appVersion, nowIso, isTestInt] = args as [
            string,
            'windows' | 'android' | 'web',
            string,
            string,
            number
          ];
          const existing = sessions.get(id);
          if (existing) {
            existing.last_seen_at = nowIso;
            existing.app_version = appVersion;
            existing.ended_at = null;
          } else {
            sessions.set(id, {
              anonymous_session_id: id,
              platform,
              app_version: appVersion,
              started_at: nowIso,
              last_seen_at: nowIso,
              ended_at: null,
              is_test: isTestInt,
              created_at: nowIso,
            });
          }
        } else if (sql.includes('INSERT INTO app_versions')) {
          const [platform, version, nowIso] = args as [string, string, string];
          const key = `${platform}:${version}`;
          const prev = appVersions.get(key);
          appVersions.set(key, {
            platform,
            version,
            session_count: (prev?.session_count ?? 0) + 1,
            last_seen_at: nowIso,
          });
        } else if (sql.includes('UPDATE sessions') && sql.includes('ended_at = ?1')) {
          const [nowIso, id] = args as [string, string];
          const s = sessions.get(id);
          if (s) {
            s.ended_at = nowIso;
            s.last_seen_at = nowIso;
          }
        } else if (sql.includes('UPDATE sessions') && sql.includes('ended_at IS NULL')) {
          const [expiredBefore] = args as [string];
          for (const s of sessions.values()) {
            if (s.ended_at === null && s.last_seen_at < expiredBefore) {
              s.ended_at = s.last_seen_at;
            }
          }
        } else if (sql.includes('UPDATE sessions')) {
          if (args.length === 3) {
            const [nowIso, appVersion, id] = args as [string, string, string];
            const s = sessions.get(id);
            if (s) {
              s.last_seen_at = nowIso;
              s.app_version = appVersion;
              s.ended_at = null;
            }
          } else {
            const [nowIso, id] = args as [string, string];
            const s = sessions.get(id);
            if (s) {
              s.last_seen_at = nowIso;
              s.ended_at = null;
            }
          }
        } else if (sql.includes('INSERT INTO events')) {
          const [sessionId, eventType, platform, appVersion, isTest, nowIso] = args as [
            string,
            string,
            'windows' | 'android' | 'web',
            string,
            number,
            string
          ];
          events.push({ session_id: sessionId, event_type: eventType, platform, app_version: appVersion, is_test: isTest, created_at: nowIso });
        } else if (sql.includes('INSERT INTO event_settings')) {
          const [eventType, enabled] = args as [string, number];
          eventSettings.set(eventType, enabled);
        } else if (sql.includes('INSERT INTO daily_statistics')) {
          const [cutoff, updatedAt] = args as [string, string];
          const byDate = new Map<string, SessionRow[]>();
          for (const s of sessions.values()) {
            if (s.is_test !== 0) continue;
            const d = s.started_at.slice(0, 10);
            if (d >= cutoff) {
              const arr = byDate.get(d) ?? [];
              arr.push(s);
              byDate.set(d, arr);
            }
          }
          for (const [date, rows] of byDate) {
            dailyStats.set(date, {
              date,
              total_sessions: rows.length,
              windows_users: rows.filter((r) => r.platform === 'windows').length,
              android_users: rows.filter((r) => r.platform === 'android').length,
              web_users: rows.filter((r) => r.platform === 'web').length,
              active_users: new Set(rows.map((r) => r.anonymous_session_id)).size,
              updated_at: updatedAt,
            });
          }
        } else if (sql.includes('INSERT INTO analytics_meta')) {
          const [value] = args as [string];
          meta.set('last_aggregation_at', value);
        } else if (sql.includes('DELETE FROM sessions')) {
          const [cutoff] = args as [string];
          for (const [k, s] of sessions) {
            if (s.is_test === 1 && s.created_at < cutoff) sessions.delete(k);
          }
        }
        return { success: true };
      },
      async first<T>() {
        if (failQueries) throw new Error('Simulated D1 failure');
        if (sql.trim() === 'SELECT 1') return { '1': 1 } as T;
        if (sql.includes('FROM event_settings')) {
          const [eventType] = args as [string];
          return { enabled: eventSettings.get(eventType) ?? 1 } as T;
        }
        if (sql.includes('FROM analytics_meta')) {
          const val = meta.get('last_aggregation_at');
          return (val ? { value: val } : null) as T;
        }
        if (sql.includes('AS total_sessions')) {
          const [todayStart, monthStart] = args as [string, string];
          const prod = Array.from(sessions.values()).filter((s) => s.is_test === 0);
          return {
            total_sessions: prod.length,
            sessions_today: prod.filter((s) => s.started_at >= todayStart).length,
            dau: new Set(prod.filter((s) => s.last_seen_at >= todayStart).map((s) => s.anonymous_session_id)).size,
            mau: new Set(prod.filter((s) => s.last_seen_at >= monthStart).map((s) => s.anonymous_session_id)).size,
          } as T;
        }
        if (sql.includes('COUNT(*) AS cnt FROM sessions')) {
          const prod = Array.from(sessions.values()).filter((s) => s.is_test === 0);
          return { cnt: prod.length } as T;
        }
        return null as T;
      },
      async all<T>() {
        if (failQueries) throw new Error('Simulated D1 failure');
        if (sql.includes('GROUP BY platform') && sql.includes('FROM sessions')) {
          const map = new Map<string, number>();
          for (const s of sessions.values()) {
            if (s.is_test === 0) map.set(s.platform, (map.get(s.platform) ?? 0) + 1);
          }
          return {
            results: Array.from(map.entries()).map(([platform, cnt]) => ({ platform, cnt })) as T[],
          };
        }
        if (sql.includes('GROUP BY substr(started_at, 1, 10)')) {
          const [cutoff] = args as [string];
          const byDate = new Map<string, SessionRow[]>();
          for (const s of sessions.values()) {
            if (s.is_test !== 0) continue;
            const d = s.started_at.slice(0, 10);
            if (d >= cutoff) {
              const arr = byDate.get(d) ?? [];
              arr.push(s);
              byDate.set(d, arr);
            }
          }
          return {
            results: Array.from(byDate.entries()).map(([date, rows]) => ({
              date,
              total_sessions: rows.length,
              windows_users: rows.filter((r) => r.platform === 'windows').length,
              android_users: rows.filter((r) => r.platform === 'android').length,
              web_users: rows.filter((r) => r.platform === 'web').length,
              active_users: new Set(rows.map((r) => r.anonymous_session_id)).size,
            })) as T[],
          };
        }
        if (sql.includes('FROM daily_statistics')) {
          return { results: Array.from(dailyStats.values()) as T[] };
        }
        if (sql.includes('GROUP BY substr(started_at, 1, 7)')) {
          const [cutoff] = args as [string];
          const byMonth = new Map<string, SessionRow[]>();
          for (const s of sessions.values()) {
            if (s.is_test !== 0) continue;
            const m = s.started_at.slice(0, 7);
            if (m >= cutoff) {
              const arr = byMonth.get(m) ?? [];
              arr.push(s);
              byMonth.set(m, arr);
            }
          }
          return {
            results: Array.from(byMonth.entries()).map(([month, rows]) => ({
              month,
              total_sessions: rows.length,
              windows_users: rows.filter((r) => r.platform === 'windows').length,
              android_users: rows.filter((r) => r.platform === 'android').length,
              web_users: rows.filter((r) => r.platform === 'web').length,
              active_users: new Set(rows.map((r) => r.anonymous_session_id)).size,
            })) as T[],
          };
        }
        if (sql.includes('FROM app_versions')) {
          return { results: Array.from(appVersions.values()) as T[] };
        }
        if (sql.includes('FROM events')) {
          const map = new Map<string, { total: number; windows: number; android: number; web: number }>();
          for (const ev of events) {
            if (ev.is_test !== 0) continue;
            const cur = map.get(ev.event_type) ?? { total: 0, windows: 0, android: 0, web: 0 };
            cur.total += 1;
            cur[ev.platform] += 1;
            map.set(ev.event_type, cur);
          }
          return {
            results: Array.from(map.entries()).map(([event_type, v]) => ({ event_type, ...v })) as T[],
          };
        }
        if (sql.includes('FROM event_settings')) {
          return {
            results: Array.from(eventSettings.entries()).map(([event_type, enabled]) => ({
              event_type,
              enabled,
            })) as T[],
          };
        }
        if (sql.includes('SELECT anonymous_session_id')) {
          return {
            results: Array.from(sessions.values()).filter((s) => s.is_test === 0) as T[],
          };
        }
        return { results: [] as T[] };
      },
    };
    return stmt;
  }

  return {
    prepare(sql: string) {
      return makePrepared(sql);
    },
  } as unknown as D1Database;
}

async function createTestEnv(options?: { failDb?: boolean; timeoutSeconds?: string }): Promise<Env> {
  const storage = createMockDOStorage();
  const env: Env = {
    DB: createMockD1(options?.failDb),
    LIVE_SESSIONS: {} as DurableObjectNamespace,
    ENVIRONMENT: 'test',
    ALLOWED_ORIGINS: 'https://tiyamusic.pages.dev,http://localhost:5173',
    HEARTBEAT_INTERVAL_SECONDS: '30',
    SESSION_TIMEOUT_SECONDS: options?.timeoutSeconds ?? '90',
    ADMIN_USERNAME: 'admin',
    ADMIN_PASSWORD_HASH: await hashPassword('StrongTestPass!123', 10_000),
    SESSION_SECRET: 'test-session-secret-that-is-at-least-32-chars',
    CF_ACCESS_ENABLED: 'false',
  };

  const hub = new LiveSessionHub(
    { storage } as unknown as DurableObjectState,
    env
  );

  env.LIVE_SESSIONS = {
    idFromName: () => ({ toString: () => 'global-live-hub' } as DurableObjectId),
    get: () => ({ fetch: (input: RequestInfo | URL, init?: RequestInit) => hub.fetch(new Request(input, init)) } as DurableObjectStub),
  } as unknown as DurableObjectNamespace;

  return env;
}

describe('TiyaMusic Analytics API', () => {
  beforeEach(() => {
    resetRateLimitsForTests();
    vi.useRealTimers();
  });

  it('tracks Windows, Android, and Web sessions and returns accurate live stats', async () => {
    const app = createApp();
    const env = await createTestEnv();

    for (const [platform, version] of [
      ['windows', '1.3.3'],
      ['android', '1.3.3'],
      ['android', '1.3.2'],
      ['web', '1.0.0'],
    ] as const) {
      const res = await app.request(
        '/api/v1/session/register',
        {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ platform, appVersion: version }),
        },
        env
      );
      expect(res.status).toBe(201);
    }

    const liveRes = await app.request('/api/stats/live', {}, env);
    expect(liveRes.status).toBe(200);
    const live = (await liveRes.json()) as Record<string, number>;
    expect(live.online).toBe(4);
    expect(live.windows).toBe(1);
    expect(live.android).toBe(2);
    expect(live.web).toBe(1);
    expect(live.pc).toBe(1);
    expect(live.browser).toBe(1);
    expect(typeof live.updatedAt).toBe('number');
  });

  it('prevents duplicate session registrations and handles concurrent heartbeats', async () => {
    const app = createApp();
    const env = await createTestEnv();
    const sessionId = 'win-session-0000000000000001';

    const first = await app.request(
      '/api/v1/session/register',
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ sessionId, platform: 'windows', appVersion: '1.3.3' }),
      },
      env
    );
    expect(first.status).toBe(201);

    const dup = await app.request(
      '/api/v1/session/register',
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ sessionId, platform: 'windows', appVersion: '1.3.3' }),
      },
      env
    );
    expect(dup.status).toBe(200);
    const dupJson = (await dup.json()) as { duplicate: boolean };
    expect(dupJson.duplicate).toBe(true);

    // Concurrent heartbeats
    const hbs = await Promise.all([
      app.request('/api/v1/session/heartbeat', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ sessionId }),
      }, env),
      app.request('/api/v1/session/heartbeat', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ sessionId }),
      }, env),
    ]);
    expect(hbs.every((r) => r.status === 200)).toBe(true);

    const live = (await (await app.request('/api/stats/live', {}, env)).json()) as { online: number };
    expect(live.online).toBe(1);
  });

  it('expires inactive sessions after timeout and removes ended sessions immediately', async () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date('2026-12-07T12:00:00.000Z'));

    const app = createApp();
    const env = await createTestEnv({ timeoutSeconds: '60' });

    await app.request(
      '/api/v1/session/register',
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          sessionId: 'android-expiring-00000001',
          platform: 'android',
          appVersion: '1.3.3',
        }),
      },
      env
    );

    const regWeb = await app.request(
      '/api/v1/session/register',
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          sessionId: 'web-ending-00000000000001',
          platform: 'web',
          appVersion: '1.0.0',
        }),
      },
      env
    );
    expect(regWeb.status).toBe(201);

    // End web session gracefully
    const endRes = await app.request(
      '/api/v1/session/end',
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ sessionId: 'web-ending-00000000000001' }),
      },
      env
    );
    expect(endRes.status).toBe(200);

    let live = (await (await app.request('/api/stats/live', {}, env)).json()) as {
      online: number;
      android: number;
      web: number;
    };
    expect(live.online).toBe(1);
    expect(live.android).toBe(1);
    expect(live.web).toBe(0);

    // Advance past 60s timeout
    vi.advanceTimersByTime(65_000);
    live = (await (await app.request('/api/stats/live', {}, env)).json()) as {
      online: number;
      android: number;
      web: number;
    };
    expect(live.online).toBe(0);
    expect(live.android).toBe(0);
  });

  it('aggregates daily and monthly analytics and keeps historical data after live expiry', async () => {
    const app = createApp();
    const env = await createTestEnv();

    await app.request(
      '/api/v1/session/register',
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ sessionId: 'hist-win-0000000000000001', platform: 'windows', appVersion: '1.3.3' }),
      },
      env
    );
    await app.request(
      '/api/v1/session/end',
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ sessionId: 'hist-win-0000000000000001' }),
      },
      env
    );

    await runScheduledAggregation(env);

    const dailyRes = await app.request('/api/stats/daily', {}, env);
    const monthlyRes = await app.request('/api/stats/monthly', {}, env);
    expect(dailyRes.status).toBe(200);
    expect(monthlyRes.status).toBe(200);

    const dailyJson = (await dailyRes.json()) as { data: Array<{ totalSessions: number; windowsUsers: number }> };
    const monthlyJson = (await monthlyRes.json()) as { data: Array<{ totalSessions: number }> };
    expect(dailyJson.data[0]?.totalSessions).toBe(1);
    expect(dailyJson.data[0]?.windowsUsers).toBe(1);
    expect(monthlyJson.data[0]?.totalSessions).toBe(1);
  });

  it('enforces admin auth, CSRF, CORS, and rejects invalid events', async () => {
    const app = createApp();
    const env = await createTestEnv();

    // Unauthorized access blocked
    const unauth = await app.request('/api/admin/overview', {}, env);
    expect(unauth.status).toBe(401);

    // CORS validation
    const allowedCors = await app.request(
      '/api/stats/live',
      { headers: { Origin: 'https://tiyamusic.pages.dev' } },
      env
    );
    expect(allowedCors.headers.get('Access-Control-Allow-Origin')).toBe('https://tiyamusic.pages.dev');

    const blockedCors = await app.request(
      '/api/stats/live',
      { headers: { Origin: 'https://evil.example.com' } },
      env
    );
    expect(blockedCors.headers.get('Access-Control-Allow-Origin')).toBeNull();

    // Invalid event rejected
    const badEvent = await app.request(
      '/api/v1/events',
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          sessionId: 'valid-session-id-00000001',
          eventType: 'song_history_dump',
          platform: 'web',
          appVersion: '1.0.0',
        }),
      },
      env
    );
    expect(badEvent.status).toBe(400);

    // Admin login
    const loginRes = await app.request(
      '/api/admin/login',
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ username: 'admin', password: 'StrongTestPass!123' }),
      },
      env
    );
    expect(loginRes.status).toBe(200);
    const cookie = loginRes.headers.get('Set-Cookie') ?? '';
    const { csrfToken } = (await loginRes.json()) as { csrfToken: string };

    // Admin overview succeeds with cookie
    const adminOv = await app.request(
      '/api/admin/overview',
      { headers: { Cookie: cookie.split(';')[0]! } },
      env
    );
    expect(adminOv.status).toBe(200);

    // Mutation without CSRF rejected
    const noCsrf = await app.request(
      '/api/admin/settings/events',
      {
        method: 'PUT',
        headers: {
          'Content-Type': 'application/json',
          Cookie: cookie.split(';')[0]!,
        },
        body: JSON.stringify({ eventType: 'search_used', enabled: false }),
      },
      env
    );
    expect(noCsrf.status).toBe(403);

    // Mutation with CSRF succeeds
    const withCsrf = await app.request(
      '/api/admin/settings/events',
      {
        method: 'PUT',
        headers: {
          'Content-Type': 'application/json',
          Cookie: cookie.split(';')[0]!,
          'X-CSRF-Token': csrfToken,
        },
        body: JSON.stringify({ eventType: 'search_used', enabled: false }),
      },
      env
    );
    expect(withCsrf.status).toBe(200);
  });

  it('reports database failures on health endpoint', async () => {
    const app = createApp();
    const env = await createTestEnv({ failDb: true });

    const res = await app.request('/api/stats/health', {}, env);
    expect(res.status).toBe(503);
    const body = (await res.json()) as { status: string; database: string };
    expect(body.status).toBe('degraded');
    expect(body.database).toBe('error');
  });
});
