import { useEffect, useState } from 'react';
import {
  Activity,
  Calendar,
  CalendarDays,
  Globe,
  Monitor,
  Smartphone,
  Users,
} from 'lucide-react';
import {
  Area,
  AreaChart,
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
import type {
  DailyStatPoint,
  MonthlyStatPoint,
  PlatformStat,
  VersionStatPoint,
} from '@tiyamusic/analytics-shared';
import { apiClient, type AdminOverview } from '../api/client';
import { StatCard } from '../components/StatCard';

const PLATFORM_COLORS: Record<string, string> = {
  windows: '#3b82f6',
  android: '#10b981',
  web: '#ff5c7c',
};

export function OverviewPage() {
  const [overview, setOverview] = useState<AdminOverview | null>(null);
  const [platforms, setPlatforms] = useState<PlatformStat[]>([]);
  const [daily, setDaily] = useState<DailyStatPoint[]>([]);
  const [monthly, setMonthly] = useState<MonthlyStatPoint[]>([]);
  const [versions, setVersions] = useState<VersionStatPoint[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    async function load() {
      try {
        const [ov, pl, an, ver] = await Promise.all([
          apiClient.getAdminOverview(),
          apiClient.getAdminPlatforms(),
          apiClient.getAdminAnalytics(30, 12),
          apiClient.getAdminVersions(),
        ]);
        if (!active) return;
        setOverview(ov);
        setPlatforms(pl.platforms);
        setDaily(an.daily);
        setMonthly(an.monthly);
        setVersions(ver.versions.slice(0, 8));
        setError(null);
      } catch (err) {
        if (!active) return;
        setError(err instanceof Error ? err.message : 'Failed to load overview');
      }
    }
    void load();
    return () => {
      active = false;
    };
  }, []);

  if (error) {
    return (
      <div className="rounded-xl border border-red-500/30 bg-red-500/10 p-4 text-sm text-red-400">
        {error}
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard
          title="Live Online Users"
          value={overview?.onlineUsers ?? 0}
          subtitle="Active within timeout window"
          icon={Activity}
          highlight
        />
        <StatCard
          title="Total Sessions"
          value={overview?.totalSessions ?? 0}
          subtitle={`${overview?.sessionsToday ?? 0} registered today`}
          icon={Users}
        />
        <StatCard
          title="Daily Active Users"
          value={overview?.dailyActiveUsers ?? 0}
          subtitle="Unique anonymous sessions today"
          icon={CalendarDays}
        />
        <StatCard
          title="Monthly Active Users"
          value={overview?.monthlyActiveUsers ?? 0}
          subtitle="Unique anonymous sessions this month"
          icon={Calendar}
        />
      </div>

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
        <StatCard
          title="Windows Users (Live)"
          value={overview?.windowsUsers ?? 0}
          subtitle="Windows desktop client"
          icon={Monitor}
        />
        <StatCard
          title="Android Users (Live)"
          value={overview?.androidUsers ?? 0}
          subtitle="Android mobile client"
          icon={Smartphone}
        />
        <StatCard
          title="Web Users (Live)"
          value={overview?.webUsers ?? 0}
          subtitle="Browser & tiyamusic.pages.dev"
          icon={Globe}
        />
      </div>

      <div className="grid grid-cols-1 gap-6 xl:grid-cols-3">
        <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900 xl:col-span-2">
          <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
            User Activity Over Time (Last 30 Days)
          </h3>
          <div className="mt-4 h-72">
            <ResponsiveContainer width="100%" height="100%">
              <AreaChart data={daily}>
                <CartesianGrid strokeDasharray="3 3" stroke="#27272a" opacity={0.4} />
                <XAxis dataKey="date" tick={{ fontSize: 11, fill: '#71717a' }} />
                <YAxis tick={{ fontSize: 11, fill: '#71717a' }} />
                <Tooltip
                  contentStyle={{
                    backgroundColor: '#16181f',
                    border: '1px solid #27272a',
                    borderRadius: '8px',
                    fontSize: '12px',
                  }}
                />
                <Area
                  type="monotone"
                  dataKey="activeUsers"
                  name="Active Users"
                  stroke="#ff5c7c"
                  fill="#ff5c7c"
                  fillOpacity={0.2}
                />
                <Area
                  type="monotone"
                  dataKey="totalSessions"
                  name="Total Sessions"
                  stroke="#3b82f6"
                  fill="#3b82f6"
                  fillOpacity={0.12}
                />
              </AreaChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
          <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
            Platform Distribution
          </h3>
          <div className="mt-4 h-56">
            <ResponsiveContainer width="100%" height="100%">
              <PieChart>
                <Pie
                  data={platforms}
                  dataKey="sessions"
                  nameKey="platform"
                  cx="50%"
                  cy="50%"
                  innerRadius={52}
                  outerRadius={80}
                  paddingAngle={4}
                >
                  {platforms.map((entry) => (
                    <Cell
                      key={entry.platform}
                      fill={PLATFORM_COLORS[entry.platform] ?? '#71717a'}
                    />
                  ))}
                </Pie>
                <Tooltip
                  contentStyle={{
                    backgroundColor: '#16181f',
                    border: '1px solid #27272a',
                    borderRadius: '8px',
                    fontSize: '12px',
                  }}
                />
              </PieChart>
            </ResponsiveContainer>
          </div>
          <div className="mt-2 space-y-1.5 text-xs">
            {platforms.map((p) => (
              <div key={p.platform} className="flex items-center justify-between">
                <span className="flex items-center gap-2 capitalize text-zinc-600 dark:text-zinc-300">
                  <span
                    className="h-2.5 w-2.5 rounded-full"
                    style={{ backgroundColor: PLATFORM_COLORS[p.platform] }}
                  />
                  {p.platform}
                </span>
                <span className="font-medium tabular-nums text-zinc-900 dark:text-zinc-100">
                  {p.sessions.toLocaleString()} ({p.percentage}%)
                </span>
              </div>
            ))}
          </div>
        </div>
      </div>

      <div className="grid grid-cols-1 gap-6 xl:grid-cols-2">
        <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
          <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
            Monthly Active Users (Last 12 Months)
          </h3>
          <div className="mt-4 h-64">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={monthly}>
                <CartesianGrid strokeDasharray="3 3" stroke="#27272a" opacity={0.4} />
                <XAxis dataKey="month" tick={{ fontSize: 11, fill: '#71717a' }} />
                <YAxis tick={{ fontSize: 11, fill: '#71717a' }} />
                <Tooltip
                  contentStyle={{
                    backgroundColor: '#16181f',
                    border: '1px solid #27272a',
                    borderRadius: '8px',
                    fontSize: '12px',
                  }}
                />
                <Bar dataKey="activeUsers" name="MAU" fill="#10b981" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div className="rounded-xl border border-zinc-200 bg-white p-5 dark:border-zinc-800/80 dark:bg-surface-900">
          <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
            Top Application Versions
          </h3>
          <div className="mt-4 h-64">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={versions} layout="vertical">
                <CartesianGrid strokeDasharray="3 3" stroke="#27272a" opacity={0.4} />
                <XAxis type="number" tick={{ fontSize: 11, fill: '#71717a' }} />
                <YAxis
                  type="category"
                  dataKey="version"
                  width={110}
                  tick={{ fontSize: 11, fill: '#71717a' }}
                />
                <Tooltip
                  contentStyle={{
                    backgroundColor: '#16181f',
                    border: '1px solid #27272a',
                    borderRadius: '8px',
                    fontSize: '12px',
                  }}
                />
                <Bar dataKey="sessions" name="Sessions" fill="#3b82f6" radius={[0, 4, 4, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>
      </div>
    </div>
  );
}
