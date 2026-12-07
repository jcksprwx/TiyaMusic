import { useEffect, useState } from 'react';
import { Activity, Database, HardDrive, RefreshCw, Server } from 'lucide-react';
import type { HealthStatusResponse } from '@tiyamusic/analytics-shared';
import { apiClient } from '../api/client';
import { StatCard } from '../components/StatCard';

export function ApiHealthPage() {
  const [health, setHealth] = useState<HealthStatusResponse | null>(null);

  async function refresh() {
    const res = await apiClient.getHealth();
    setHealth(res);
  }

  useEffect(() => {
    void refresh();
  }, []);

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div className="text-xs text-zinc-500 dark:text-zinc-400">
          Last checked: {health ? new Date(health.timestamp).toLocaleString() : '—'}
        </div>
        <button
          onClick={() => void refresh()}
          className="inline-flex items-center gap-1.5 rounded-lg border border-zinc-200 bg-white px-3 py-1.5 text-xs font-medium text-zinc-700 hover:bg-zinc-50 dark:border-zinc-800 dark:bg-surface-900 dark:text-zinc-200"
        >
          <RefreshCw className="h-3.5 w-3.5" /> Check Health
        </button>
      </div>

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard
          title="API Status"
          value={health?.api.toUpperCase() ?? '—'}
          icon={Server}
          highlight={health?.api === 'ok'}
        />
        <StatCard
          title="D1 Database"
          value={health?.database.toUpperCase() ?? '—'}
          icon={Database}
        />
        <StatCard
          title="Durable Object"
          value={health?.durableObject.toUpperCase() ?? '—'}
          icon={HardDrive}
        />
        <StatCard
          title="Total Requests"
          value={health?.requestStats.totalRequests ?? 0}
          subtitle={`${health?.requestStats.errorCount ?? 0} errors recorded`}
          icon={Activity}
        />
      </div>

      <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
        <div className="flex items-center justify-between">
          <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
            Last Scheduled Aggregation
          </h3>
          <span className="font-mono text-xs text-zinc-500">
            {health?.lastAggregationAt ?? 'Not run yet'}
          </span>
        </div>
      </div>

      <div className="rounded-xl border border-zinc-200 bg-white dark:border-zinc-800/80 dark:bg-surface-900">
        <div className="border-b border-zinc-200 px-5 py-3.5 dark:border-zinc-800">
          <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
            Recent API Errors
          </h3>
        </div>
        <div className="divide-y divide-zinc-200 text-xs dark:divide-zinc-800/70">
          {!health || health.recentErrors.length === 0 ? (
            <div className="px-5 py-8 text-center text-zinc-500">
              No recent API errors.
            </div>
          ) : (
            health.recentErrors.map((err, i) => (
              <div key={`${err.timestamp}-${i}`} className="flex items-center justify-between px-5 py-3">
                <div>
                  <span className="font-mono text-red-400">{err.path}</span>
                  <span className="ml-2 text-zinc-500">{err.message}</span>
                </div>
                <span className="font-mono text-zinc-400">{err.timestamp}</span>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
