import { useEffect, useState } from 'react';
import {
  Bar,
  BarChart,
  CartesianGrid,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from 'recharts';
import type { VersionStatPoint } from '@tiyamusic/analytics-shared';
import { apiClient } from '../api/client';

export function VersionsPage() {
  const [versions, setVersions] = useState<VersionStatPoint[]>([]);

  useEffect(() => {
    void apiClient.getAdminVersions().then((r) => setVersions(r.versions));
  }, []);

  return (
    <div className="space-y-6">
      <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
        <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
          Application Version Distribution
        </h3>
        <div className="mt-4 h-72">
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={versions.slice(0, 12)}>
              <CartesianGrid strokeDasharray="3 3" stroke="#27272a" opacity={0.4} />
              <XAxis dataKey="version" tick={{ fontSize: 11, fill: '#71717a' }} />
              <YAxis tick={{ fontSize: 11, fill: '#71717a' }} />
              <Tooltip />
              <Bar dataKey="sessions" name="Sessions" fill="#3b82f6" radius={[4, 4, 0, 0]} />
            </BarChart>
          </ResponsiveContainer>
        </div>
      </div>

      <div className="rounded-xl border border-zinc-200 bg-white dark:border-zinc-800/80 dark:bg-surface-900 overflow-x-auto">
        <table className="w-full text-left text-xs">
          <thead className="border-b border-zinc-200 text-zinc-500 dark:border-zinc-800 dark:text-zinc-400">
            <tr>
              <th className="px-5 py-3 font-medium">Platform</th>
              <th className="px-5 py-3 font-medium">Version</th>
              <th className="px-5 py-3 font-medium">Sessions</th>
              <th className="px-5 py-3 font-medium">Share</th>
              <th className="px-5 py-3 font-medium">Last Seen (UTC)</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-zinc-200 dark:divide-zinc-800/70">
            {versions.length === 0 ? (
              <tr>
                <td colSpan={5} className="px-5 py-8 text-center text-zinc-500">
                  No application versions recorded yet.
                </td>
              </tr>
            ) : (
              versions.map((v) => (
                <tr key={`${v.platform}-${v.version}`}>
                  <td className="px-5 py-3 capitalize font-medium">{v.platform}</td>
                  <td className="px-5 py-3 font-mono">{v.version}</td>
                  <td className="px-5 py-3 tabular-nums">{v.sessions.toLocaleString()}</td>
                  <td className="px-5 py-3 tabular-nums">{v.percentage}%</td>
                  <td className="px-5 py-3 font-mono text-zinc-500">{v.lastSeenAt}</td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
