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
import type { MonthlyStatPoint } from '@tiyamusic/analytics-shared';
import { apiClient } from '../api/client';

export function MonthlyAnalyticsPage() {
  const [monthly, setMonthly] = useState<MonthlyStatPoint[]>([]);

  useEffect(() => {
    void apiClient.getAdminAnalytics(30, 12).then((r) => setMonthly(r.monthly));
  }, []);

  return (
    <div className="space-y-6">
      <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
        <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
          Monthly Activity (Last 12 Months)
        </h3>
        <div className="mt-4 h-80">
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={monthly}>
              <CartesianGrid strokeDasharray="3 3" stroke="#27272a" opacity={0.4} />
              <XAxis dataKey="month" tick={{ fontSize: 11, fill: '#71717a' }} />
              <YAxis tick={{ fontSize: 11, fill: '#71717a' }} />
              <Tooltip />
              <Legend />
              <Bar dataKey="activeUsers" name="MAU" fill="#10b981" radius={[4, 4, 0, 0]} />
              <Bar dataKey="totalSessions" name="Total Sessions" fill="#3b82f6" radius={[4, 4, 0, 0]} />
            </BarChart>
          </ResponsiveContainer>
        </div>
      </div>

      <div className="rounded-xl border border-zinc-200 bg-white dark:border-zinc-800/80 dark:bg-surface-900 overflow-x-auto">
        <table className="w-full text-left text-xs">
          <thead className="border-b border-zinc-200 text-zinc-500 dark:border-zinc-800 dark:text-zinc-400">
            <tr>
              <th className="px-5 py-3 font-medium">Month (UTC)</th>
              <th className="px-5 py-3 font-medium">MAU</th>
              <th className="px-5 py-3 font-medium">Total Sessions</th>
              <th className="px-5 py-3 font-medium">Windows</th>
              <th className="px-5 py-3 font-medium">Android</th>
              <th className="px-5 py-3 font-medium">Web</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-zinc-200 dark:divide-zinc-800/70">
            {monthly.length === 0 ? (
              <tr>
                <td colSpan={6} className="px-5 py-8 text-center text-zinc-500">
                  No monthly records yet.
                </td>
              </tr>
            ) : (
              [...monthly].reverse().map((m) => (
                <tr key={m.month}>
                  <td className="px-5 py-3 font-mono">{m.month}</td>
                  <td className="px-5 py-3 tabular-nums">{m.activeUsers}</td>
                  <td className="px-5 py-3 tabular-nums">{m.totalSessions}</td>
                  <td className="px-5 py-3 tabular-nums">{m.windowsUsers}</td>
                  <td className="px-5 py-3 tabular-nums">{m.androidUsers}</td>
                  <td className="px-5 py-3 tabular-nums">{m.webUsers}</td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
