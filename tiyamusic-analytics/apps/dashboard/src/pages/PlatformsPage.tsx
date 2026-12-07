import { useEffect, useState } from 'react';
import {
  Bar,
  BarChart,
  CartesianGrid,
  Cell,
  Pie,
  PieChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from 'recharts';
import type { PlatformStat } from '@tiyamusic/analytics-shared';
import { apiClient } from '../api/client';

const COLORS: Record<string, string> = {
  windows: '#3b82f6',
  android: '#10b981',
  web: '#ff5c7c',
};

export function PlatformsPage() {
  const [platforms, setPlatforms] = useState<PlatformStat[]>([]);

  useEffect(() => {
    void apiClient.getAdminPlatforms().then((r) => setPlatforms(r.platforms));
  }, []);

  return (
    <div className="space-y-6">
      <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
          <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
            Session Share by Platform
          </h3>
          <div className="mt-4 h-72">
            <ResponsiveContainer width="100%" height="100%">
              <PieChart>
                <Pie
                  data={platforms}
                  dataKey="sessions"
                  nameKey="platform"
                  cx="50%"
                  cy="50%"
                  innerRadius={60}
                  outerRadius={95}
                  paddingAngle={4}
                >
                  {platforms.map((p) => (
                    <Cell key={p.platform} fill={COLORS[p.platform] ?? '#71717a'} />
                  ))}
                </Pie>
                <Tooltip />
              </PieChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
          <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
            Live vs Historical Sessions
          </h3>
          <div className="mt-4 h-72">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={platforms}>
                <CartesianGrid strokeDasharray="3 3" stroke="#27272a" opacity={0.4} />
                <XAxis dataKey="platform" tick={{ fontSize: 12, fill: '#71717a' }} />
                <YAxis tick={{ fontSize: 12, fill: '#71717a' }} />
                <Tooltip />
                <Bar dataKey="sessions" name="Total Sessions" fill="#3b82f6" radius={[4, 4, 0, 0]} />
                <Bar dataKey="online" name="Online Now" fill="#ff5c7c" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>
      </div>

      <div className="rounded-xl border border-zinc-200 bg-white dark:border-zinc-800/80 dark:bg-surface-900">
        <table className="w-full text-left text-sm">
          <thead className="border-b border-zinc-200 text-xs text-zinc-500 dark:border-zinc-800 dark:text-zinc-400">
            <tr>
              <th className="px-5 py-3 font-medium">Platform</th>
              <th className="px-5 py-3 font-medium">Online Now</th>
              <th className="px-5 py-3 font-medium">Total Sessions</th>
              <th className="px-5 py-3 font-medium">Share</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-zinc-200 dark:divide-zinc-800/70">
            {platforms.map((p) => (
              <tr key={p.platform}>
                <td className="px-5 py-3.5 font-medium capitalize text-zinc-900 dark:text-zinc-100">
                  {p.platform}
                </td>
                <td className="px-5 py-3.5 tabular-nums text-emerald-500">{p.online}</td>
                <td className="px-5 py-3.5 tabular-nums text-zinc-700 dark:text-zinc-300">
                  {p.sessions.toLocaleString()}
                </td>
                <td className="px-5 py-3.5 tabular-nums text-zinc-500">{p.percentage}%</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
