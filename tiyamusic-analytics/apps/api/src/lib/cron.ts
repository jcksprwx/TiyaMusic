import type { Env } from '../types';

/**
 * Scheduled job:
 * 1. Aggregates production sessions into `daily_statistics` for the last 2 days (idempotent upsert).
 * 2. Marks stale unclosed sessions older than `SESSION_TIMEOUT_SECONDS` as ended.
 * 3. Cleans up ephemeral test sessions older than 1 hour so test runs never bloat D1.
 * 4. Records `last_aggregation_at` in `analytics_meta`.
 */
export async function runScheduledAggregation(env: Env, now = new Date()): Promise<void> {
  const nowIso = now.toISOString();
  const twoDaysAgo = new Date(now.getTime() - 2 * 86_400_000).toISOString().slice(0, 10);

  // 1. Roll up daily_statistics
  await env.DB.prepare(
    `INSERT INTO daily_statistics (
       date, total_sessions, windows_users, android_users, web_users, active_users, updated_at
     )
     SELECT
       substr(started_at, 1, 10) AS date,
       COUNT(*) AS total_sessions,
       SUM(CASE WHEN platform = 'windows' THEN 1 ELSE 0 END) AS windows_users,
       SUM(CASE WHEN platform = 'android' THEN 1 ELSE 0 END) AS android_users,
       SUM(CASE WHEN platform = 'web' THEN 1 ELSE 0 END) AS web_users,
       COUNT(DISTINCT anonymous_session_id) AS active_users,
       ?2 AS updated_at
     FROM sessions
     WHERE is_test = 0 AND substr(started_at, 1, 10) >= ?1
     GROUP BY substr(started_at, 1, 10)
     ON CONFLICT(date) DO UPDATE SET
       total_sessions = excluded.total_sessions,
       windows_users = excluded.windows_users,
       android_users = excluded.android_users,
       web_users = excluded.web_users,
       active_users = excluded.active_users,
       updated_at = excluded.updated_at`
  )
    .bind(twoDaysAgo, nowIso)
    .run();

  // 2. Close expired open sessions in D1
  const timeoutSec = Number(env.SESSION_TIMEOUT_SECONDS) || 90;
  const expiredBefore = new Date(now.getTime() - timeoutSec * 1000).toISOString();
  await env.DB.prepare(
    `UPDATE sessions
     SET ended_at = last_seen_at
     WHERE ended_at IS NULL AND last_seen_at < ?1`
  )
    .bind(expiredBefore)
    .run();

  // 3. Remove test sessions/events older than 1 hour
  const testCutoff = new Date(now.getTime() - 3_600_000).toISOString();
  await env.DB.prepare(`DELETE FROM sessions WHERE is_test = 1 AND created_at < ?1`)
    .bind(testCutoff)
    .run();
  await env.DB.prepare(`DELETE FROM events WHERE is_test = 1 AND created_at < ?1`)
    .bind(testCutoff)
    .run();

  // 4. Record aggregation timestamp
  await env.DB.prepare(
    `INSERT INTO analytics_meta (key, value)
     VALUES ('last_aggregation_at', ?1)
     ON CONFLICT(key) DO UPDATE SET value = excluded.value`
  )
    .bind(nowIso)
    .run();
}
