import {
  DEFAULT_HEARTBEAT_INTERVAL_SECONDS,
  type EventType,
  type Platform,
} from '@tiyamusic/analytics-shared';

export interface TiyaAnalyticsConfig {
  /** Base URL of the TiyaMusic Analytics Worker, e.g. https://tiyamusic-api.<subdomain>.workers.dev */
  apiBaseUrl: string;
  platform: Platform;
  appVersion: string;
  /** Optional override for heartbeat interval in ms (defaults to server value or 30s) */
  heartbeatIntervalMs?: number;
  /** Max retries with exponential backoff on transient failures (default 3) */
  maxRetries?: number;
  /** Request timeout in ms (default 5000) */
  timeoutMs?: number;
  /** Optional callback for non-fatal telemetry warnings (never throws) */
  onError?: (error: unknown) => void;
}

export class TiyaAnalyticsClient {
  private readonly apiBaseUrl: string;
  private readonly platform: Platform;
  private readonly appVersion: string;
  private readonly maxRetries: number;
  private readonly timeoutMs: number;
  private readonly onError?: (error: unknown) => void;

  private sessionId: string | null = null;
  private heartbeatIntervalMs: number;
  private heartbeatTimer: ReturnType<typeof setInterval> | null = null;
  private registerPromise: Promise<string | null> | null = null;
  private ended = false;
  private unloadBound = false;

  constructor(config: TiyaAnalyticsConfig) {
    this.apiBaseUrl = config.apiBaseUrl.replace(/\/+$/, '');
    this.platform = config.platform;
    this.appVersion = config.appVersion;
    this.heartbeatIntervalMs =
      config.heartbeatIntervalMs ?? DEFAULT_HEARTBEAT_INTERVAL_SECONDS * 1000;
    this.maxRetries = config.maxRetries ?? 3;
    this.timeoutMs = config.timeoutMs ?? 5000;
    this.onError = config.onError;
  }

  private generateAnonymousId(): string {
    if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
      return crypto.randomUUID();
    }
    const bytes = new Uint8Array(16);
    crypto.getRandomValues(bytes);
    return Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
  }

  private async postWithRetry(path: string, payload: unknown): Promise<Response | null> {
    let attempt = 0;
    while (attempt <= this.maxRetries) {
      const controller = new AbortController();
      const timer = setTimeout(() => controller.abort(), this.timeoutMs);
      try {
        const res = await fetch(`${this.apiBaseUrl}${path}`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(payload),
          signal: controller.signal,
          keepalive: path === '/api/v1/session/end',
        });
        clearTimeout(timer);
        if (res.ok || (res.status >= 400 && res.status < 500 && res.status !== 429)) {
          return res;
        }
      } catch (err) {
        clearTimeout(timer);
        if (attempt === this.maxRetries) {
          this.onError?.(err);
          return null;
        }
      }

      const backoffMs = Math.min(8000, 500 * 2 ** attempt);
      await new Promise((r) => setTimeout(r, backoffMs));
      attempt += 1;
    }
    return null;
  }

  /**
   * Registers an anonymous session (deduplicated if called concurrently).
   * Never throws; returns null if the API is unreachable.
   */
  async register(): Promise<string | null> {
    if (this.sessionId && !this.ended) {
      return this.sessionId;
    }
    if (this.registerPromise) {
      return this.registerPromise;
    }

    this.ended = false;
    const candidateId = this.generateAnonymousId();

    this.registerPromise = (async () => {
      try {
        const res = await this.postWithRetry('/api/v1/session/register', {
          sessionId: candidateId,
          platform: this.platform,
          appVersion: this.appVersion,
        });
        if (!res || !res.ok) return null;

        const data = (await res.json()) as {
          sessionId: string;
          heartbeatIntervalSeconds?: number;
        };
        this.sessionId = data.sessionId;
        if (
          typeof data.heartbeatIntervalSeconds === 'number' &&
          data.heartbeatIntervalSeconds >= 10
        ) {
          this.heartbeatIntervalMs = data.heartbeatIntervalSeconds * 1000;
        }
        return this.sessionId;
      } catch (err) {
        this.onError?.(err);
        return null;
      } finally {
        this.registerPromise = null;
      }
    })();

    return this.registerPromise;
  }

  startHeartbeat(): void {
    if (this.heartbeatTimer !== null) return;
    this.bindBrowserUnload();

    this.heartbeatTimer = setInterval(() => {
      void this.sendHeartbeat();
    }, this.heartbeatIntervalMs);
  }

  stopHeartbeat(): void {
    if (this.heartbeatTimer !== null) {
      clearInterval(this.heartbeatTimer);
      this.heartbeatTimer = null;
    }
  }

  private async sendHeartbeat(): Promise<void> {
    if (this.ended) return;
    if (!this.sessionId) {
      await this.register();
      return;
    }
    const res = await this.postWithRetry('/api/v1/session/heartbeat', {
      sessionId: this.sessionId,
      platform: this.platform,
      appVersion: this.appVersion,
    });
    // If session expired on server, re-register seamlessly
    if (res && res.status === 404) {
      this.sessionId = null;
      await this.register();
    }
  }

  async trackEvent(eventType: EventType): Promise<void> {
    try {
      const id = this.sessionId ?? (await this.register());
      if (!id) return;
      await this.postWithRetry('/api/v1/events', {
        sessionId: id,
        eventType,
        platform: this.platform,
        appVersion: this.appVersion,
      });
    } catch (err) {
      this.onError?.(err);
    }
  }

  async end(): Promise<void> {
    this.ended = true;
    this.stopHeartbeat();
    const id = this.sessionId;
    this.sessionId = null;
    if (!id) return;

    try {
      if (typeof navigator !== 'undefined' && typeof navigator.sendBeacon === 'function') {
        const blob = new Blob([JSON.stringify({ sessionId: id })], {
          type: 'application/json',
        });
        navigator.sendBeacon(`${this.apiBaseUrl}/api/v1/session/end`, blob);
        return;
      }
      await this.postWithRetry('/api/v1/session/end', { sessionId: id });
    } catch (err) {
      this.onError?.(err);
    }
  }

  private bindBrowserUnload(): void {
    if (this.unloadBound || typeof window === 'undefined') return;
    this.unloadBound = true;
    window.addEventListener('pagehide', () => {
      void this.end();
    });
  }
}
