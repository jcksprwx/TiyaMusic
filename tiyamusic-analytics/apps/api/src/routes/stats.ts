import { Hono } from 'hono';
import type { HealthStatusResponse, LiveStatsResponse } from '@tiyamusic/analytics-shared';
import type { ApiErrorEntry, Env } from '../types';
import {
  getDailyActivity,
  getEventStats,
  getLastAggregationAt,
  getMonthlyActivity,
  getOverviewCounts,
  getPlatformDistribution,
  getVersionDistribution,
} from '../lib/db';
import { getLiveHubStub } from './session';

export interface RuntimeMetrics {
  totalRequests: number;
  errorCount: number;
  recentErrors: ApiErrorEntry[];
}

export const runtimeMetrics: RuntimeMetrics = {
  totalRequests: 0,
  errorCount: 0,
  recentErrors: [],
};

export function recordApiError(path: string, message: string): void {
  runtimeMetrics.errorCount += 1;
  runtimeMetrics.recentErrors.unshift({
    timestamp: new Date().toISOString(),
    path,
    message,
  });
  if (runtimeMetrics.recentErrors.length > 25) {
    runtimeMetrics.recentErrors.length = 25;
  }
}

export async function fetchLiveStats(env: Env, includeTest = false): Promise<LiveStatsResponse> {
  const stub = getLiveHubStub(env);
  const query = includeTest ? '?includeTest=1' : '';
  const resp = await stub.fetch(`https://live-hub/stats${query}`);
  if (!resp.ok) {
    throw new Error(`Durable Object returned ${resp.status}`);
  }
  return (await resp.json()) as LiveStatsResponse;
}

export const statsRoutes = new Hono<{ Bindings: Env }>();

statsRoutes.get('/live', async (c) => {
  const includeTest = c.req.query('includeTest') === '1';
  const live = await fetchLiveStats(c.env, includeTest);
  return c.json(live);
});

statsRoutes.get('/overview', async (c) => {
  const [live, counts] = await Promise.all([
    fetchLiveStats(c.env),
    getOverviewCounts(c.env.DB),
  ]);
  return c.json({
    totalSessions: counts.totalSessions,
    onlineUsers: live.online,
    sessionsToday: counts.sessionsToday,
    dailyActiveUsers: counts.dailyActiveUsers,
    monthlyActiveUsers: counts.monthlyActiveUsers,
    updatedAt: live.updatedAt,
  });
});

statsRoutes.get('/platforms', async (c) => {
  const live = await fetchLiveStats(c.env);
  const platforms = await getPlatformDistribution(c.env.DB, {
    windows: live.windows,
    android: live.android,
    web: live.web,
  });
  return c.json({ platforms, updatedAt: live.updatedAt });
});

statsRoutes.get('/daily', async (c) => {
  const rawDays = Number(c.req.query('days') ?? 30);
  const days = Number.isInteger(rawDays) && rawDays >= 1 && rawDays <= 90 ? rawDays : 30;
  const daily = await getDailyActivity(c.env.DB, days);
  return c.json({ days, data: daily });
});

statsRoutes.get('/monthly', async (c) => {
  const rawMonths = Number(c.req.query('months') ?? 12);
  const months = Number.isInteger(rawMonths) && rawMonths >= 1 && rawMonths <= 24 ? rawMonths : 12;
  const monthly = await getMonthlyActivity(c.env.DB, months);
  return c.json({ months, data: monthly });
});

statsRoutes.get('/versions', async (c) => {
  const versions = await getVersionDistribution(c.env.DB);
  return c.json({ versions });
});

statsRoutes.get('/events', async (c) => {
  const events = await getEventStats(c.env.DB);
  return c.json({ events });
});

statsRoutes.get('/health', async (c) => {
  let database: 'ok' | 'error' = 'ok';
  let durableObject: 'ok' | 'error' = 'ok';
  let lastAggregationAt: string | null = null;

  try {
    await c.env.DB.prepare('SELECT 1').first();
    lastAggregationAt = await getLastAggregationAt(c.env.DB);
  } catch (err) {
    database = 'error';
    recordApiError('/api/stats/health', err instanceof Error ? err.message : 'D1 check failed');
  }

  try {
    const stub = getLiveHubStub(c.env);
    const resp = await stub.fetch('https://live-hub/health');
    if (!resp.ok) durableObject = 'error';
  } catch (err) {
    durableObject = 'error';
    recordApiError('/api/stats/health', err instanceof Error ? err.message : 'DO check failed');
  }

  const payload: HealthStatusResponse = {
    status: database === 'ok' && durableObject === 'ok' ? 'ok' : 'degraded',
    api: 'ok',
    database,
    durableObject,
    lastAggregationAt,
    recentErrors: runtimeMetrics.recentErrors,
    requestStats: {
      totalRequests: runtimeMetrics.totalRequests,
      errorCount: runtimeMetrics.errorCount,
    },
    timestamp: new Date().toISOString(),
  };

  return c.json(payload, payload.status === 'ok' ? 200 : 503);
});
