import { useEffect, useState } from 'react';
import {
  Bar,
  BarChart,
  CartesianGrid,
  Legend,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from 'recharts';
import type { DailyStatPoint } from '@tiyamusic/analytics-shared';
import { apiClient } from '../api/client';

export function DailyAnalyticsPage() {
  const [daily, setDaily] = useState<DailyStatPoint[]>([]);

  useEffect(() => {
    void apiClient.getAdminAnalytics(30, 12).then((r) => setDaily(r.daily));
  }, []);

  return (
    <div className="space-y-6">
      <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
        <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
          Daily Sessions by Platform (Last 30 Days)
        </h3>
        <div className="mt-4 h-80">
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={daily}>
              <CartesianGrid strokeDasharray="3 3" stroke="#27272a" opacity={0.4} />
              <XAxis dataKey="date" tick={{ fontSize: 11, fill: '#71717a' }} />
              <YAxis tick={{ fontSize: 11, fill: '#71717a' }} />
              <Tooltip />
              <Legend />
              <Bar dataKey="windowsUsers" name="Windows" stackId="a" fill="#3b82f6" />
              <Bar dataKey="androidUsers" name="Android" stackId="a" fill="#10b981" />
              <Bar dataKey="webUsers" name="Web" stackId="a" fill="#ff5c7c" />
            </BarChart>
          </ResponsiveContainer>
        </div>
      </div>

      <div className="rounded-xl border border-zinc-200 bg-white dark:border-zinc-800/80 dark:bg-surface-900 overflow-x-auto">
        <table className="w-full text-left text-xs">
          <thead className="border-b border-zinc-200 text-zinc-500 dark:border-zinc-800 dark:text-zinc-400">
            <tr>
              <th className="px-5 py-3 font-medium">Date (UTC)</th>
              <th className="px-5 py-3 font-medium">Active Users</th>
              <th className="px-5 py-3 font-medium">Total Sessions</th>
              <th className="px-5 py-3 font-medium">Windows</th>
              <th className="px-5 py-3 font-medium">Android</th>
              <th className="px-5 py-3 font-medium">Web</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-zinc-200 dark:divide-zinc-800/70">
            {daily.length === 0 ? (
              <tr>
                <td colSpan={6} className="px-5 py-8 text-center text-zinc-500">
                  No daily records yet.
                </td>
              </tr>
            ) : (
              [...daily].reverse().map((d) => (
                <tr key={d.date}>
                  <td className="px-5 py-3 font-mono">{d.date}</td>
                  <td className="px-5 py-3 tabular-nums">{d.activeUsers}</td>
                  <td className="px-5 py-3 tabular-nums">{d.totalSessions}</td>
                  <td className="px-5 py-3 tabular-nums">{d.windowsUsers}</td>
                  <td className="px-5 py-3 tabular-nums">{d.androidUsers}</td>
                  <td className="px-5 py-3 tabular-nums">{d.webUsers}</td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
