-- TiyaMusic Analytics D1 Schema (SQLite)
-- All timestamps stored as ISO-8601 UTC strings.

CREATE TABLE IF NOT EXISTS sessions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  anonymous_session_id TEXT NOT NULL UNIQUE,
  platform TEXT NOT NULL CHECK (platform IN ('windows', 'android', 'web')),
  app_version TEXT NOT NULL,
  started_at TEXT NOT NULL,
  last_seen_at TEXT NOT NULL,
  ended_at TEXT,
  is_test INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_sessions_platform_started
  ON sessions (platform, started_at);

CREATE INDEX IF NOT EXISTS idx_sessions_last_seen
  ON sessions (last_seen_at);

CREATE INDEX IF NOT EXISTS idx_sessions_started_test
  ON sessions (is_test, started_at);

CREATE INDEX IF NOT EXISTS idx_sessions_ended_at
  ON sessions (ended_at);

CREATE TABLE IF NOT EXISTS daily_statistics (
  date TEXT PRIMARY KEY,
  total_sessions INTEGER NOT NULL DEFAULT 0,
  windows_users INTEGER NOT NULL DEFAULT 0,
  android_users INTEGER NOT NULL DEFAULT 0,
  web_users INTEGER NOT NULL DEFAULT 0,
  active_users INTEGER NOT NULL DEFAULT 0,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  session_id TEXT NOT NULL,
  event_type TEXT NOT NULL CHECK (
    event_type IN (
      'app_open',
      'app_close',
      'search_used',
      'playlist_created',
      'download_started',
      'download_completed',
      'settings_opened'
    )
  ),
  platform TEXT NOT NULL CHECK (platform IN ('windows', 'android', 'web')),
  app_version TEXT NOT NULL,
  is_test INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_events_type_created
  ON events (is_test, event_type, created_at);

CREATE INDEX IF NOT EXISTS idx_events_session_id
  ON events (session_id);

CREATE TABLE IF NOT EXISTS app_versions (
  platform TEXT NOT NULL CHECK (platform IN ('windows', 'android', 'web')),
  version TEXT NOT NULL,
  session_count INTEGER NOT NULL DEFAULT 1,
  last_seen_at TEXT NOT NULL,
  PRIMARY KEY (platform, version)
);

CREATE INDEX IF NOT EXISTS idx_app_versions_last_seen
  ON app_versions (last_seen_at DESC);

CREATE TABLE IF NOT EXISTS event_settings (
  event_type TEXT PRIMARY KEY,
  enabled INTEGER NOT NULL DEFAULT 1,
  updated_at TEXT NOT NULL
);

INSERT OR IGNORE INTO event_settings (event_type, enabled, updated_at) VALUES
  ('app_open', 1, '1970-01-01T00:00:00.000Z'),
  ('app_close', 1, '1970-01-01T00:00:00.000Z'),
  ('search_used', 1, '1970-01-01T00:00:00.000Z'),
  ('playlist_created', 1, '1970-01-01T00:00:00.000Z'),
  ('download_started', 1, '1970-01-01T00:00:00.000Z'),
  ('download_completed', 1, '1970-01-01T00:00:00.000Z'),
  ('settings_opened', 1, '1970-01-01T00:00:00.000Z');

CREATE TABLE IF NOT EXISTS analytics_meta (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
