import type { LucideIcon } from 'lucide-react';

interface StatCardProps {
  title: string;
  value: string | number;
  subtitle?: string;
  icon: LucideIcon;
  highlight?: boolean;
}

export function StatCard({ title, value, subtitle, icon: Icon, highlight }: StatCardProps) {
  return (
    <div
      className={`rounded-xl border p-5 transition-colors ${
        highlight
          ? 'border-accent-500/40 bg-accent-500/5 dark:bg-accent-500/10'
          : 'border-zinc-200 bg-white dark:border-zinc-800/80 dark:bg-surface-900'
      }`}
    >
      <div className="flex items-center justify-between">
        <span className="text-xs font-medium uppercase tracking-wider text-zinc-500 dark:text-zinc-400">
          {title}
        </span>
        <div
          className={`flex h-8 w-8 items-center justify-center rounded-lg ${
            highlight
              ? 'bg-accent-500/15 text-accent-500'
              : 'bg-zinc-100 text-zinc-600 dark:bg-surface-800 dark:text-zinc-300'
          }`}
        >
          <Icon className="h-4 w-4" />
        </div>
      </div>
      <div className="mt-3 text-2xl font-semibold tracking-tight tabular-nums text-zinc-900 dark:text-zinc-50">
        {typeof value === 'number' ? value.toLocaleString() : value}
      </div>
      {subtitle && (
        <p className="mt-1 text-xs text-zinc-500 dark:text-zinc-400">{subtitle}</p>
      )}
    </div>
  );
}
