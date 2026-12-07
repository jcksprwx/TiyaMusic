export interface Env {
  DB: D1Database;
  LIVE_SESSIONS: DurableObjectNamespace;
  ENVIRONMENT: string;
  ALLOWED_ORIGINS: string;
  HEARTBEAT_INTERVAL_SECONDS: string;
  SESSION_TIMEOUT_SECONDS: string;
  ADMIN_USERNAME?: string;
  ADMIN_PASSWORD_HASH?: string;
  SESSION_SECRET?: string;
  CF_ACCESS_ENABLED?: string;
  CF_ACCESS_TEAM_DOMAIN?: string;
  CF_ACCESS_AUD?: string;
}

export interface ApiErrorEntry {
  timestamp: string;
  path: string;
  message: string;
}

export interface AdminSessionClaims {
  sub: string;
  csrf: string;
  exp: number;
  iat: number;
}
