import type {
  DailyStatPoint,
  EventStatPoint,
  EventType,
  HealthStatusResponse,
  LiveStatsResponse,
  MonthlyStatPoint,
  Platform,
  PlatformStat,
  VersionStatPoint,
} from '@tiyamusic/analytics-shared';

const API_BASE = (import.meta.env.VITE_API_BASE_URL as string | undefined)?.replace(/\/+$/, '') ?? '';

let csrfToken = '';

export function setCsrfToken(token: string): void {
  csrfToken = token;
}

export class ApiError extends Error {
  constructor(
    public readonly status: number,
    message: string
  ) {
    super(message);
    this.name = 'ApiError';
  }
}

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  const headers = new Headers(init.headers);
  if (init.body && !headers.has('Content-Type')) {
    headers.set('Content-Type', 'application/json');
  }
  if (init.method && init.method !== 'GET' && init.method !== 'HEAD' && csrfToken) {
    headers.set('X-CSRF-Token', csrfToken);
  }

  const res = await fetch(`${API_BASE}${path}`, {
    ...init,
    headers,
    credentials: 'include',
  });

  if (!res.ok) {
    let msg = `Request failed (${res.status})`;
    try {
      const errBody = (await res.json()) as { error?: string };
      if (errBody.error) msg = errBody.error;
    } catch {
      // ignore non-JSON errors
    }
    throw new ApiError(res.status, msg);
  }
  return (await res.json()) as T;
}

export interface AuthSession {
  authenticated: boolean;
  username?: string;
  csrfToken?: string;
  expiresAt?: number;
}

export interface AdminOverview {
  totalSessions: number;
  onlineUsers: number;
  windowsUsers: number;
  androidUsers: number;
  webUsers: number;
  sessionsToday: number;
  dailyActiveUsers: number;
  monthlyActiveUsers: number;
  updatedAt: number;
}

export interface AdminSessionsResponse {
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
  liveSessions: Array<{
    sessionId: string;
    platform: Platform;
    appVersion: string;
    startedAt: number;
    lastSeenAt: number;
  }>;
  updatedAt: number;
}

export const apiClient = {
  getMe: () => request<AuthSession>('/api/admin/me'),
  login: async (username: string, password: string) => {
    const res = await request<AuthSession>('/api/admin/login', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    });
    if (res.csrfToken) setCsrfToken(res.csrfToken);
    return res;
  },
  logout: async () => {
    await request('/api/admin/logout', { method: 'POST' });
    setCsrfToken('');
  },
  getLiveStats: () => request<LiveStatsResponse>('/api/stats/live'),
  getAdminOverview: () => request<AdminOverview>('/api/admin/overview'),
  getAdminSessions: (page = 1, pageSize = 25, platform?: Platform) => {
    const params = new URLSearchParams({ page: String(page), pageSize: String(pageSize) });
    if (platform) params.set('platform', platform);
    return request<AdminSessionsResponse>(`/api/admin/sessions?${params.toString()}`);
  },
  getAdminAnalytics: (days = 30, months = 12) =>
    request<{ daily: DailyStatPoint[]; monthly: MonthlyStatPoint[] }>(
      `/api/admin/analytics?days=${days}&months=${months}`
    ),
  getAdminPlatforms: () =>
    request<{ platforms: PlatformStat[]; updatedAt: number }>('/api/admin/platforms'),
  getAdminVersions: () => request<{ versions: VersionStatPoint[] }>('/api/admin/versions'),
  getAdminEvents: () => request<{ events: EventStatPoint[] }>('/api/admin/events'),
  toggleEventSetting: (eventType: EventType, enabled: boolean) =>
    request<{ ok: boolean; events: EventStatPoint[] }>('/api/admin/settings/events', {
      method: 'PUT',
      body: JSON.stringify({ eventType, enabled }),
    }),
  triggerAggregation: () =>
    request<{ ok: boolean; aggregatedAt: string }>('/api/admin/aggregate', { method: 'POST' }),
  getHealth: () => request<HealthStatusResponse>('/api/stats/health'),
};
