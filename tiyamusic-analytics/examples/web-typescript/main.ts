import { TiyaAnalyticsClient } from '@tiyamusic/analytics-sdk';

const analytics = new TiyaAnalyticsClient({
  apiBaseUrl: 'https://tiyamusic-api.<YOUR_WORKERS_SUBDOMAIN>.workers.dev',
  platform: 'web',
  appVersion: '1.3.3',
});

export async function initWebAnalytics(): Promise<void> {
  await analytics.register();
  analytics.startHeartbeat();
  await analytics.trackEvent('app_open');
}

export function trackSearchUsed(): void {
  void analytics.trackEvent('search_used');
}

export function stopWebAnalytics(): void {
  void analytics.end();
}
