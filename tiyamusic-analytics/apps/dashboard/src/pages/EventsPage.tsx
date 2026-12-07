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
import type { EventStatPoint } from '@tiyamusic/analytics-shared';
import { apiClient } from '../api/client';

export function EventsPage() {
  const [events, setEvents] = useState<EventStatPoint[]>([]);

  useEffect(() => {
    void apiClient.getAdminEvents().then((r) => setEvents(r.events));
  }, []);

  return (
    <div className="space-y-6">
      <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
        <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
          Anonymous Event Volume by Platform
        </h3>
        <div className="mt-4 h-72">
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={events}>
              <CartesianGrid strokeDasharray="3 3" stroke="#27272a" opacity={0.4} />
              <XAxis dataKey="eventType" tick={{ fontSize: 11, fill: '#71717a' }} />
              <YAxis tick={{ fontSize: 11, fill: '#71717a' }} />
              <Tooltip />
              <Legend />
              <Bar dataKey="windows" name="Windows" stackId="e" fill="#3b82f6" />
              <Bar dataKey="android" name="Android" stackId="e" fill="#10b981" />
              <Bar dataKey="web" name="Web" stackId="e" fill="#ff5c7c" />
            </BarChart>
          </ResponsiveContainer>
        </div>
      </div>

      <div className="rounded-xl border border-zinc-200 bg-white dark:border-zinc-800/80 dark:bg-surface-900 overflow-x-auto">
        <table className="w-full text-left text-xs">
          <thead className="border-b border-zinc-200 text-zinc-500 dark:border-zinc-800 dark:text-zinc-400">
            <tr>
              <th className="px-5 py-3 font-medium">Event Type</th>
              <th className="px-5 py-3 font-medium">Collection</th>
              <th className="px-5 py-3 font-medium">Total</th>
              <th className="px-5 py-3 font-medium">Windows</th>
              <th className="px-5 py-3 font-medium">Android</th>
              <th className="px-5 py-3 font-medium">Web</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-zinc-200 dark:divide-zinc-800/70">
            {events.map((ev) => (
              <tr key={ev.eventType}>
                <td className="px-5 py-3 font-mono font-medium">{ev.eventType}</td>
                <td className="px-5 py-3">
                  <span
                    className={`rounded-full px-2 py-0.5 text-[11px] font-medium ${
                      ev.enabled
                        ? 'bg-emerald-500/15 text-emerald-500'
                        : 'bg-zinc-500/15 text-zinc-400'
                    }`}
                  >
                    {ev.enabled ? 'Enabled' : 'Disabled'}
                  </span>
                </td>
                <td className="px-5 py-3 tabular-nums font-medium">{ev.count.toLocaleString()}</td>
                <td className="px-5 py-3 tabular-nums">{ev.windows.toLocaleString()}</td>
                <td className="px-5 py-3 tabular-nums">{ev.android.toLocaleString()}</td>
                <td className="px-5 py-3 tabular-nums">{ev.web.toLocaleString()}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
