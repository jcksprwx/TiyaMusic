import type { LiveStatsResponse, Platform } from '@tiyamusic/analytics-shared';
import type { Env } from '../types';

export interface ActiveSessionRecord {
  sessionId: string;
  platform: Platform;
  appVersion: string;
  startedAt: number;
  lastSeenAt: number;
  isTest: boolean;
}

const DEFAULT_TIMEOUT_MS = 90_000;
const ALARM_INTERVAL_MS = 30_000;

/**
 * Durable Object managing live active sessions in memory + durable storage.
 * Guarantees expired sessions are never counted as online and concurrent
 * heartbeats are serialized by the single-threaded Durable Object model.
 */
export class LiveSessionHub implements DurableObject {
  private sessions = new Map<string, ActiveSessionRecord>();
  private initialized = false;

  constructor(
    private readonly state: DurableObjectState,
    private readonly env: Env
  ) {}

  private getTimeoutMs(): number {
    const raw = Number(this.env.SESSION_TIMEOUT_SECONDS);
    if (Number.isFinite(raw) && raw >= 10 && raw <= 3600) {
      return raw * 1000;
    }
    return DEFAULT_TIMEOUT_MS;
  }

  private async ensureLoaded(): Promise<void> {
    if (this.initialized) return;
    const stored = await this.state.storage.list<ActiveSessionRecord>({ prefix: 's:' });
    for (const [key, rec] of stored) {
      this.sessions.set(key.slice(2), rec);
    }
    this.initialized = true;
  }

  private async pruneExpired(now = Date.now()): Promise<number> {
    const timeoutMs = this.getTimeoutMs();
    const expiredKeys: string[] = [];
    for (const [id, rec] of this.sessions) {
      if (now - rec.lastSeenAt > timeoutMs) {
        this.sessions.delete(id);
        expiredKeys.push(`s:${id}`);
      }
    }
    if (expiredKeys.length > 0) {
      await this.state.storage.delete(expiredKeys);
    }
    return expiredKeys.length;
  }

  private async scheduleCleanupAlarm(now = Date.now()): Promise<void> {
    if (this.sessions.size > 0) {
      const currentAlarm = await this.state.storage.getAlarm();
      if (currentAlarm === null) {
        await this.state.storage.setAlarm(now + ALARM_INTERVAL_MS);
      }
    }
  }

  private computeLiveStats(now = Date.now(), includeTest = false): LiveStatsResponse {
    const timeoutMs = this.getTimeoutMs();
    let windows = 0;
    let android = 0;
    let web = 0;

    for (const rec of this.sessions.values()) {
      if (!includeTest && rec.isTest) continue;
      if (now - rec.lastSeenAt > timeoutMs) continue;
      if (rec.platform === 'windows') windows += 1;
      else if (rec.platform === 'android') android += 1;
      else if (rec.platform === 'web') web += 1;
    }

    return {
      online: windows + android + web,
      windows,
      android,
      web,
      pc: windows,
      browser: web,
      updatedAt: now,
    };
  }

  async alarm(): Promise<void> {
    await this.ensureLoaded();
    const now = Date.now();
    await this.pruneExpired(now);
    await this.scheduleCleanupAlarm(now);
  }

  async fetch(request: Request): Promise<Response> {
    await this.ensureLoaded();
    const url = new URL(request.url);
    const now = Date.now();

    if (request.method === 'POST' && url.pathname === '/register') {
      const body = (await request.json()) as {
        sessionId: string;
        platform: Platform;
        appVersion: string;
        isTest?: boolean;
      };
      await this.pruneExpired(now);

      const existing = this.sessions.get(body.sessionId);
      const record: ActiveSessionRecord = existing
        ? {
            ...existing,
            platform: body.platform,
            appVersion: body.appVersion,
            lastSeenAt: now,
          }
        : {
            sessionId: body.sessionId,
            platform: body.platform,
            appVersion: body.appVersion,
            startedAt: now,
            lastSeenAt: now,
            isTest: Boolean(body.isTest),
          };

      this.sessions.set(body.sessionId, record);
      await this.state.storage.put(`s:${body.sessionId}`, record);
      await this.scheduleCleanupAlarm(now);

      return Response.json({
        duplicate: Boolean(existing),
        session: record,
      });
    }

    if (request.method === 'POST' && url.pathname === '/heartbeat') {
      const body = (await request.json()) as {
        sessionId: string;
        platform?: Platform;
        appVersion?: string;
      };
      await this.pruneExpired(now);

      const existing = this.sessions.get(body.sessionId);
      if (!existing) {
        return Response.json({ found: false }, { status: 404 });
      }

      const updated: ActiveSessionRecord = {
        ...existing,
        platform: body.platform ?? existing.platform,
        appVersion: body.appVersion ?? existing.appVersion,
        lastSeenAt: now,
      };
      this.sessions.set(body.sessionId, updated);
      await this.state.storage.put(`s:${body.sessionId}`, updated);
      await this.scheduleCleanupAlarm(now);

      return Response.json({ found: true, session: updated });
    }

    if (request.method === 'POST' && url.pathname === '/end') {
      const body = (await request.json()) as { sessionId: string };
      const existed = this.sessions.delete(body.sessionId);
      if (existed) {
        await this.state.storage.delete(`s:${body.sessionId}`);
      }
      return Response.json({ ended: existed });
    }

    if (request.method === 'GET' && url.pathname === '/stats') {
      const includeTest = url.searchParams.get('includeTest') === '1';
      await this.pruneExpired(now);
      return Response.json(this.computeLiveStats(now, includeTest));
    }

    if (request.method === 'GET' && url.pathname === '/sessions') {
      const includeTest = url.searchParams.get('includeTest') === '1';
      await this.pruneExpired(now);
      const list = Array.from(this.sessions.values())
        .filter((s) => includeTest || !s.isTest)
        .sort((a, b) => b.lastSeenAt - a.lastSeenAt)
        .slice(0, 200);
      return Response.json({ sessions: list, updatedAt: now });
    }

    if (request.method === 'GET' && url.pathname === '/health') {
      await this.pruneExpired(now);
      return Response.json({ ok: true, activeCount: this.sessions.size, updatedAt: now });
    }

    return Response.json({ error: 'Not found' }, { status: 404 });
  }
}
