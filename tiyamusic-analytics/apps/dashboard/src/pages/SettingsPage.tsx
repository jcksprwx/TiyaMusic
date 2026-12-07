import { useEffect, useState } from 'react';
import { Play } from 'lucide-react';
import type { EventStatPoint, EventType } from '@tiyamusic/analytics-shared';
import { apiClient } from '../api/client';

export function SettingsPage() {
  const [events, setEvents] = useState<EventStatPoint[]>([]);
  const [aggregating, setAggregating] = useState(false);
  const [aggMsg, setAggMsg] = useState<string | null>(null);

  useEffect(() => {
    void apiClient.getAdminEvents().then((r) => setEvents(r.events));
  }, []);

  async function toggleEvent(eventType: EventType, enabled: boolean) {
    const res = await apiClient.toggleEventSetting(eventType, enabled);
    setEvents(res.events);
  }

  async function runAggregation() {
    setAggregating(true);
    setAggMsg(null);
    try {
      const res = await apiClient.triggerAggregation();
      setAggMsg(`Aggregation completed at ${new Date(res.aggregatedAt).toLocaleTimeString()}`);
    } finally {
      setAggregating(false);
    }
  }

  return (
    <div className="space-y-6">
      <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
        <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
          Anonymous Event Categories
        </h3>
        <p className="mt-1 text-xs text-zinc-500 dark:text-zinc-400">
          Enable or disable individual anonymous event categories. No search queries or private playlist data are ever collected.
        </p>

        <div className="mt-4 divide-y divide-zinc-200 dark:divide-zinc-800">
          {events.map((ev) => (
            <div key={ev.eventType} className="flex items-center justify-between py-3">
              <div>
                <div className="font-mono text-xs font-medium text-zinc-900 dark:text-zinc-100">
                  {ev.eventType}
                </div>
                <div className="text-[11px] text-zinc-500">
                  {ev.count.toLocaleString()} recorded events
                </div>
              </div>
              <button
                type="button"
                onClick={() => void toggleEvent(ev.eventType, !ev.enabled)}
                className={`relative inline-flex h-6 w-11 items-center rounded-full transition-colors ${
                  ev.enabled ? 'bg-accent-500' : 'bg-zinc-300 dark:bg-zinc-700'
                }`}
              >
                <span
                  className={`inline-block h-4 w-4 transform rounded-full bg-white transition-transform ${
                    ev.enabled ? 'translate-x-6' : 'translate-x-1'
                  }`}
                />
              </button>
            </div>
          ))}
        </div>
      </div>

      <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div>
            <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
              Manual Rollup & Cleanup
            </h3>
            <p className="mt-1 text-xs text-zinc-500 dark:text-zinc-400">
              Runs automatically every 15 minutes via Cloudflare Cron Triggers. You can also trigger an immediate rollup.
            </p>
            {aggMsg && <p className="mt-2 text-xs text-emerald-500">{aggMsg}</p>}
          </div>
          <button
            onClick={() => void runAggregation()}
            disabled={aggregating}
            className="inline-flex items-center gap-2 rounded-lg bg-accent-500 px-4 py-2 text-xs font-medium text-white hover:bg-accent-600 disabled:opacity-50"
          >
            <Play className="h-3.5 w-3.5" />
            {aggregating ? 'Running...' : 'Run Aggregation Now'}
          </button>
        </div>
      </div>
    </div>
  );
}
