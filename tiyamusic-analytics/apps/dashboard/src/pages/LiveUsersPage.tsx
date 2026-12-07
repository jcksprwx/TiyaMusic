import { useEffect, useState } from 'react';
import { Activity, Globe, Monitor, RefreshCw, Smartphone } from 'lucide-react';
import type { LiveStatsResponse } from '@tiyamusic/analytics-shared';
import { apiClient, type AdminSessionsResponse } from '../api/client';
import { StatCard } from '../components/StatCard';

export function LiveUsersPage() {
  const [live, setLive] = useState<LiveStatsResponse | null>(null);
  const [sessions, setSessions] = useState<AdminSessionsResponse['liveSessions']>([]);
  const [paused, setPaused] = useState(document.visibilityState === 'hidden');
  const [error, setError] = useState<string | null>(null);

  async function refresh() {
    try {
      const [liveRes, sessRes] = await Promise.all([
        apiClient.getLiveStats(),
        apiClient.getAdminSessions(1, 50),
      ]);
      setLive(liveRes);
      setSessions(sessRes.liveSessions);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to refresh live users');
    }
  }

  useEffect(() => {
    void refresh();

    const onVisibility = () => {
      const hidden = document.visibilityState === 'hidden';
      setPaused(hidden);
      if (!hidden) {
        void refresh();
      }
    };
    document.addEventListener('visibilitychange', onVisibility);

    const timer = setInterval(() => {
      if (document.visibilityState === 'visible') {
        void refresh();
      }
    }, 10_000);

    return () => {
      document.removeEventListener('visibilitychange', onVisibility);
      clearInterval(timer);
    };
  }, []);

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2 text-xs text-zinc-500 dark:text-zinc-400">
          <span
            className={`h-2 w-2 rounded-full ${
              paused ? 'bg-amber-400' : 'animate-pulse bg-emerald-500'
            }`}
          />
          {paused ? 'Polling paused (tab hidden)' : 'Auto-refreshing every 10s'}
          {live?.updatedAt && (
            <span>· Last updated {new Date(live.updatedAt).toLocaleTimeString()}</span>
          )}
        </div>
        <button
          onClick={() => void refresh()}
          className="inline-flex items-center gap-1.5 rounded-lg border border-zinc-200 bg-white px-3 py-1.5 text-xs font-medium text-zinc-700 hover:bg-zinc-50 dark:border-zinc-800 dark:bg-surface-900 dark:text-zinc-200 dark:hover:bg-surface-800"
        >
          <RefreshCw className="h-3.5 w-3.5" /> Refresh
        </button>
      </div>

      {error && (
        <div className="rounded-xl border border-red-500/30 bg-red-500/10 p-4 text-sm text-red-400">
          {error}
        </div>
      )}

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard
          title="Online Now"
          value={live?.online ?? 0}
          icon={Activity}
          highlight
        />
        <StatCard title="Windows" value={live?.windows ?? 0} icon={Monitor} />
        <StatCard title="Android" value={live?.android ?? 0} icon={Smartphone} />
        <StatCard title="Web" value={live?.web ?? 0} icon={Globe} />
      </div>

      <div className="rounded-xl border border-zinc-200 bg-white dark:border-zinc-800/80 dark:bg-surface-900">
        <div className="border-b border-zinc-200 px-5 py-3.5 dark:border-zinc-800">
          <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
            Active Anonymous Sessions ({sessions.length})
          </h3>
        </div>
        <div className="overflow-x-auto">
          <table className="w-full text-left text-xs">
            <thead className="border-b border-zinc-200 text-zinc-500 dark:border-zinc-800 dark:text-zinc-400">
              <tr>
                <th className="px-5 py-3 font-medium">Session ID</th>
                <th className="px-5 py-3 font-medium">Platform</th>
                <th className="px-5 py-3 font-medium">Version</th>
                <th className="px-5 py-3 font-medium">Started</th>
                <th className="px-5 py-3 font-medium">Last Heartbeat</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-zinc-200 dark:divide-zinc-800/70">
              {sessions.length === 0 ? (
                <tr>
                  <td colSpan={5} className="px-5 py-8 text-center text-zinc-500">
                    No active sessions right now.
                  </td>
                </tr>
              ) : (
                sessions.map((s) => (
                  <tr key={s.sessionId} className="hover:bg-zinc-50 dark:hover:bg-surface-850">
                    <td className="px-5 py-3 font-mono text-zinc-700 dark:text-zinc-300">
                      {s.sessionId}
                    </td>
                    <td className="px-5 py-3 capitalize text-zinc-900 dark:text-zinc-100">
                      {s.platform}
                    </td>
                    <td className="px-5 py-3 text-zinc-600 dark:text-zinc-300">
                      {s.appVersion}
                    </td>
                    <td className="px-5 py-3 tabular-nums text-zinc-500">
                      {new Date(s.startedAt).toLocaleTimeString()}
                    </td>
                    <td className="px-5 py-3 tabular-nums text-zinc-500">
                      {new Date(s.lastSeenAt).toLocaleTimeString()}
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
