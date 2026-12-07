export const PLATFORMS = ['windows', 'android', 'web'] as const;
export type Platform = (typeof PLATFORMS)[number];

export const EVENT_TYPES = [
  'app_open',
  'app_close',
  'search_used',
  'playlist_created',
  'download_started',
  'download_completed',
  'settings_opened',
] as const;
export type EventType = (typeof EVENT_TYPES)[number];

export const DEFAULT_HEARTBEAT_INTERVAL_SECONDS = 30;
export const DEFAULT_SESSION_TIMEOUT_SECONDS = 90;

export interface LiveStatsResponse {
  online: number;
  windows: number;
  android: number;
  web: number;
  pc: number;
  browser: number;
  updatedAt: number;
}

export interface OverviewStatsResponse {
  totalSessions: number;
  onlineUsers: number;
  sessionsToday: number;
  dailyActiveUsers: number;
  monthlyActiveUsers: number;
  updatedAt: number;
}

export interface PlatformStat {
  platform: Platform;
  sessions: number;
  percentage: number;
  online: number;
}

export interface DailyStatPoint {
  date: string;
  totalSessions: number;
  windowsUsers: number;
  androidUsers: number;
  webUsers: number;
  activeUsers: number;
}

export interface MonthlyStatPoint {
  month: string;
  totalSessions: number;
  windowsUsers: number;
  androidUsers: number;
  webUsers: number;
  activeUsers: number;
}

export interface VersionStatPoint {
  platform: Platform;
  version: string;
  sessions: number;
  percentage: number;
  lastSeenAt: string;
}

export interface EventStatPoint {
  eventType: EventType;
  count: number;
  windows: number;
  android: number;
  web: number;
  enabled: boolean;
}

export interface HealthStatusResponse {
  status: 'ok' | 'degraded';
  api: 'ok';
  database: 'ok' | 'error';
  durableObject: 'ok' | 'error';
  lastAggregationAt: string | null;
  recentErrors: Array<{ timestamp: string; path: string; message: string }>;
  requestStats: {
    totalRequests: number;
    errorCount: number;
  };
  timestamp: string;
}

export function isValidPlatform(value: unknown): value is Platform {
  return typeof value === 'string' && (PLATFORMS as readonly string[]).includes(value);
}

export function isValidEventType(value: unknown): value is EventType {
  return typeof value === 'string' && (EVENT_TYPES as readonly string[]).includes(value);
}
