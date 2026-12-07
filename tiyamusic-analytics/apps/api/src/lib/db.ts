import {
  EVENT_TYPES,
  PLATFORMS,
  type DailyStatPoint,
  type EventStatPoint,
  type EventType,
  type MonthlyStatPoint,
  type Platform,
  type PlatformStat,
  type VersionStatPoint,
} from '@tiyamusic/analytics-shared';

export async function insertOrTouchSession(
  db: D1Database,
  params: {
    sessionId: string;
    platform: Platform;
    appVersion: string;
    nowIso: string;
    isTest: boolean;
  }
): Promise<void> {
  const { sessionId, platform, appVersion, nowIso, isTest } = params;
  const isTestInt = isTest ? 1 : 0;

  await db
    .prepare(
      `INSERT INTO sessions (
        anonymous_session_id, platform, app_version, started_at, last_seen_at, ended_at, is_test, created_at
      ) VALUES (?1, ?2, ?3, ?4, ?4, NULL, ?5, ?4)
      ON CONFLICT(anonymous_session_id) DO UPDATE SET
        last_seen_at = excluded.last_seen_at,
        app_version = excluded.app_version,
        ended_at = NULL`
    )
    .bind(sessionId, platform, appVersion, nowIso, isTestInt)
    .run();

  if (!isTest) {
    await db
      .prepare(
        `INSERT INTO app_versions (platform, version, session_count, last_seen_at)
         VALUES (?1, ?2, 1, ?3)
         ON CONFLICT(platform, version) DO UPDATE SET
           session_count = app_versions.session_count + 1,
           last_seen_at = excluded.last_seen_at`
      )
      .bind(platform, appVersion, nowIso)
      .run();
  }
}

export async function updateSessionHeartbeat(
  db: D1Database,
  params: {
    sessionId: string;
    nowIso: string;
    appVersion?: string;
  }
): Promise<void> {
  if (params.appVersion) {
    await db
      .prepare(
        `UPDATE sessions
         SET last_seen_at = ?1, app_version = ?2, ended_at = NULL
         WHERE anonymous_session_id = ?3`
      )
      .bind(params.nowIso, params.appVersion, params.sessionId)
      .run();
  } else {
    await db
      .prepare(
        `UPDATE sessions
         SET last_seen_at = ?1, ended_at = NULL
         WHERE anonymous_session_id = ?2`
      )
      .bind(params.nowIso, params.sessionId)
      .run();
  }
}

export async function markSessionEnded(
  db: D1Database,
  sessionId: string,
  nowIso: string
): Promise<void> {
  await db
    .prepare(
      `UPDATE sessions
       SET ended_at = ?1, last_seen_at = ?1
       WHERE anonymous_session_id = ?2`
    )
    .bind(nowIso, sessionId)
    .run();
}

export async function isEventEnabled(db: D1Database, eventType: EventType): Promise<boolean> {
  const row = await db
    .prepare(`SELECT enabled FROM event_settings WHERE event_type = ?1`)
    .bind(eventType)
    .first<{ enabled: number }>();
  return row ? row.enabled === 1 : true;
}

export async function recordEvent(
  db: D1Database,
  params: {
    sessionId: string;
    eventType: EventType;
    platform: Platform;
    appVersion: string;
    nowIso: string;
    isTest: boolean;
  }
): Promise<void> {
  await db
    .prepare(
      `INSERT INTO events (session_id, event_type, platform, app_version, is_test, created_at)
       VALUES (?1, ?2, ?3, ?4, ?5, ?6)`
    )
    .bind(
      params.sessionId,
      params.eventType,
      params.platform,
      params.appVersion,
      params.isTest ? 1 : 0,
      params.nowIso
    )
    .run();
}

export async function getOverviewCounts(db: D1Database, now = new Date()): Promise<{
  totalSessions: number;
  sessionsToday: number;
  dailyActiveUsers: number;
  monthlyActiveUsers: number;
}> {
  const todayStart = `${now.toISOString().slice(0, 10)}T00:00:00.000Z`;
  const monthStartDate = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), 1));
  const monthStart = monthStartDate.toISOString();

  const row = await db
    .prepare(
      `SELECT
         COUNT(*) AS total_sessions,
         SUM(CASE WHEN started_at >= ?1 THEN 1 ELSE 0 END) AS sessions_today,
         COUNT(DISTINCT CASE WHEN last_seen_at >= ?1 THEN anonymous_session_id END) AS dau,
         COUNT(DISTINCT CASE WHEN last_seen_at >= ?2 THEN anonymous_session_id END) AS mau
       FROM sessions
       WHERE is_test = 0`
    )
    .bind(todayStart, monthStart)
    .first<{
      total_sessions: number | null;
      sessions_today: number | null;
      dau: number | null;
      mau: number | null;
    }>();

  return {
    totalSessions: Number(row?.total_sessions ?? 0),
    sessionsToday: Number(row?.sessions_today ?? 0),
    dailyActiveUsers: Number(row?.dau ?? 0),
    monthlyActiveUsers: Number(row?.mau ?? 0),
  };
}

export async function getPlatformDistribution(
  db: D1Database,
  liveCounts: Record<Platform, number>
): Promise<PlatformStat[]> {
  const res = await db
    .prepare(
      `SELECT platform, COUNT(*) AS cnt
       FROM sessions
       WHERE is_test = 0
       GROUP BY platform`
    )
    .all<{ platform: Platform; cnt: number }>();

  const counts = new Map<Platform, number>();
  for (const row of res.results) {
    counts.set(row.platform, Number(row.cnt));
  }
  const total = PLATFORMS.reduce((sum, p) => sum + (counts.get(p) ?? 0), 0);

  return PLATFORMS.map((platform) => {
    const sessions = counts.get(platform) ?? 0;
    const percentage = total > 0 ? Math.round((sessions / total) * 1000) / 10 : 0;
    return {
      platform,
      sessions,
      percentage,
      online: liveCounts[platform] ?? 0,
    };
  });
}

export async function getDailyActivity(db: D1Database, days = 30): Promise<DailyStatPoint[]> {
  const cutoff = new Date(Date.now() - days * 86_400_000).toISOString().slice(0, 10);

  // Combine persisted daily_statistics with live same-day session rollup
  const res = await db
    .prepare(
      `SELECT
         substr(started_at, 1, 10) AS date,
         COUNT(*) AS total_sessions,
         SUM(CASE WHEN platform = 'windows' THEN 1 ELSE 0 END) AS windows_users,
         SUM(CASE WHEN platform = 'android' THEN 1 ELSE 0 END) AS android_users,
         SUM(CASE WHEN platform = 'web' THEN 1 ELSE 0 END) AS web_users,
         COUNT(DISTINCT anonymous_session_id) AS active_users
       FROM sessions
       WHERE is_test = 0 AND substr(started_at, 1, 10) >= ?1
       GROUP BY substr(started_at, 1, 10)
       ORDER BY date ASC`
    )
    .bind(cutoff)
    .all<{
      date: string;
      total_sessions: number;
      windows_users: number;
      android_users: number;
      web_users: number;
      active_users: number;
    }>();

  const byDate = new Map<string, DailyStatPoint>();
  for (const r of res.results) {
    byDate.set(r.date, {
      date: r.date,
      totalSessions: Number(r.total_sessions),
      windowsUsers: Number(r.windows_users),
      androidUsers: Number(r.android_users),
      webUsers: Number(r.web_users),
      activeUsers: Number(r.active_users),
    });
  }

  // Merge archived daily_statistics for older dates whose raw sessions may have been pruned
  const archived = await db
    .prepare(
      `SELECT date, total_sessions, windows_users, android_users, web_users, active_users
       FROM daily_statistics
       WHERE date >= ?1
       ORDER BY date ASC`
    )
    .bind(cutoff)
    .all<{
      date: string;
      total_sessions: number;
      windows_users: number;
      android_users: number;
      web_users: number;
      active_users: number;
    }>();

  for (const r of archived.results) {
    if (!byDate.has(r.date)) {
      byDate.set(r.date, {
        date: r.date,
        totalSessions: Number(r.total_sessions),
        windowsUsers: Number(r.windows_users),
        androidUsers: Number(r.android_users),
        webUsers: Number(r.web_users),
        activeUsers: Number(r.active_users),
      });
    }
  }

  return Array.from(byDate.values()).sort((a, b) => a.date.localeCompare(b.date));
}

export async function getMonthlyActivity(db: D1Database, months = 12): Promise<MonthlyStatPoint[]> {
  const now = new Date();
  const start = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth() - (months - 1), 1));
  const cutoffMonth = start.toISOString().slice(0, 7);

  const res = await db
    .prepare(
      `SELECT
         substr(started_at, 1, 7) AS month,
         COUNT(*) AS total_sessions,
         SUM(CASE WHEN platform = 'windows' THEN 1 ELSE 0 END) AS windows_users,
         SUM(CASE WHEN platform = 'android' THEN 1 ELSE 0 END) AS android_users,
         SUM(CASE WHEN platform = 'web' THEN 1 ELSE 0 END) AS web_users,
         COUNT(DISTINCT anonymous_session_id) AS active_users
       FROM sessions
       WHERE is_test = 0 AND substr(started_at, 1, 7) >= ?1
       GROUP BY substr(started_at, 1, 7)
       ORDER BY month ASC`
    )
    .bind(cutoffMonth)
    .all<{
      month: string;
      total_sessions: number;
      windows_users: number;
      android_users: number;
      web_users: number;
      active_users: number;
    }>();

  return res.results.map((r) => ({
    month: r.month,
    totalSessions: Number(r.total_sessions),
    windowsUsers: Number(r.windows_users),
    androidUsers: Number(r.android_users),
    webUsers: Number(r.web_users),
    activeUsers: Number(r.active_users),
  }));
}

export async function getVersionDistribution(db: D1Database): Promise<VersionStatPoint[]> {
  const res = await db
    .prepare(
      `SELECT platform, version, session_count, last_seen_at
       FROM app_versions
       ORDER BY session_count DESC, last_seen_at DESC
       LIMIT 100`
    )
    .all<{
      platform: Platform;
      version: string;
      session_count: number;
      last_seen_at: string;
    }>();

  const total = res.results.reduce((sum, r) => sum + Number(r.session_count), 0);
  return res.results.map((r) => ({
    platform: r.platform,
    version: r.version,
    sessions: Number(r.session_count),
    percentage: total > 0 ? Math.round((Number(r.session_count) / total) * 1000) / 10 : 0,
    lastSeenAt: r.last_seen_at,
  }));
}

export async function getEventStats(db: D1Database): Promise<EventStatPoint[]> {
  const [countsRes, settingsRes] = await Promise.all([
    db
      .prepare(
        `SELECT
           event_type,
           COUNT(*) AS total,
           SUM(CASE WHEN platform = 'windows' THEN 1 ELSE 0 END) AS windows,
           SUM(CASE WHEN platform = 'android' THEN 1 ELSE 0 END) AS android,
           SUM(CASE WHEN platform = 'web' THEN 1 ELSE 0 END) AS web
         FROM events
         WHERE is_test = 0
         GROUP BY event_type`
      )
      .all<{
        event_type: EventType;
        total: number;
        windows: number;
        android: number;
        web: number;
      }>(),
    db.prepare(`SELECT event_type, enabled FROM event_settings`).all<{
      event_type: EventType;
      enabled: number;
    }>(),
  ]);

  const counts = new Map(countsRes.results.map((r) => [r.event_type, r]));
  const settings = new Map(settingsRes.results.map((r) => [r.event_type, r.enabled === 1]));

  return EVENT_TYPES.map((eventType) => {
    const c = counts.get(eventType);
    return {
      eventType,
      count: Number(c?.total ?? 0),
      windows: Number(c?.windows ?? 0),
      android: Number(c?.android ?? 0),
      web: Number(c?.web ?? 0),
      enabled: settings.get(eventType) ?? true,
    };
  });
}

export async function setEventEnabled(
  db: D1Database,
  eventType: EventType,
  enabled: boolean,
  nowIso: string
): Promise<void> {
  await db
    .prepare(
      `INSERT INTO event_settings (event_type, enabled, updated_at)
       VALUES (?1, ?2, ?3)
       ON CONFLICT(event_type) DO UPDATE SET
         enabled = excluded.enabled,
         updated_at = excluded.updated_at`
    )
    .bind(eventType, enabled ? 1 : 0, nowIso)
    .run();
}

export async function listPaginatedSessions(
  db: D1Database,
  page: number,
  pageSize: number,
  platform?: Platform
): Promise<{
  items: Array<{
    anonymousSessionId: string;
    platform: Platform;
    appVersion: string;
    startedAt: string;
    lastSeenAt: string;
    endedAt: string | null;
  }>;
  total: number;
  page: number;
  pageSize: number;
}> {
  const offset = (page - 1) * pageSize;

  const whereClause = platform ? 'WHERE is_test = 0 AND platform = ?1' : 'WHERE is_test = 0';
  const countStmt = platform
    ? db.prepare(`SELECT COUNT(*) AS cnt FROM sessions ${whereClause}`).bind(platform)
    : db.prepare(`SELECT COUNT(*) AS cnt FROM sessions ${whereClause}`);

  const totalRow = await countStmt.first<{ cnt: number }>();
  const total = Number(totalRow?.cnt ?? 0);

  const listSql = `SELECT anonymous_session_id, platform, app_version, started_at, last_seen_at, ended_at
                   FROM sessions
                   ${whereClause}
                   ORDER BY last_seen_at DESC
                   LIMIT ?${platform ? 2 : 1} OFFSET ?${platform ? 3 : 2}`;

  const listStmt = platform
    ? db.prepare(listSql).bind(platform, pageSize, offset)
    : db.prepare(listSql).bind(pageSize, offset);

  const res = await listStmt.all<{
    anonymous_session_id: string;
    platform: Platform;
    app_version: string;
    started_at: string;
    last_seen_at: string;
    ended_at: string | null;
  }>();

  return {
    items: res.results.map((r) => ({
      anonymousSessionId: r.anonymous_session_id,
      platform: r.platform,
      appVersion: r.app_version,
      startedAt: r.started_at,
      lastSeenAt: r.last_seen_at,
      endedAt: r.ended_at,
    })),
    total,
    page,
    pageSize,
  };
}

export async function getLastAggregationAt(db: D1Database): Promise<string | null> {
  const row = await db
    .prepare(`SELECT value FROM analytics_meta WHERE key = 'last_aggregation_at'`)
    .first<{ value: string }>();
  return row?.value ?? null;
}
