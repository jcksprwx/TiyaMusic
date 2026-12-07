import {
  Activity,
  BarChart3,
  Calendar,
  CalendarDays,
  HeartPulse,
  LayoutDashboard,
  Layers,
  LogOut,
  MonitorSmartphone,
  Music2,
  Settings,
  Zap,
  type LucideIcon,
} from 'lucide-react';

export type NavKey =
  | 'overview'
  | 'live'
  | 'platforms'
  | 'daily'
  | 'monthly'
  | 'versions'
  | 'events'
  | 'health'
  | 'settings';

export const NAV_ITEMS: Array<{ key: NavKey; label: string; icon: LucideIcon }> = [
  { key: 'overview', label: 'Overview', icon: LayoutDashboard },
  { key: 'live', label: 'Live Users', icon: Activity },
  { key: 'platforms', label: 'Platforms', icon: MonitorSmartphone },
  { key: 'daily', label: 'Daily Analytics', icon: CalendarDays },
  { key: 'monthly', label: 'Monthly Analytics', icon: Calendar },
  { key: 'versions', label: 'App Versions', icon: Layers },
  { key: 'events', label: 'Events', icon: Zap },
  { key: 'health', label: 'API Health', icon: HeartPulse },
  { key: 'settings', label: 'Settings', icon: Settings },
];

interface SidebarProps {
  active: NavKey;
  onSelect: (key: NavKey) => void;
  username: string;
  onLogout: () => void;
  mobileOpen: boolean;
  onCloseMobile: () => void;
}

export function Sidebar({
  active,
  onSelect,
  username,
  onLogout,
  mobileOpen,
  onCloseMobile,
}: SidebarProps) {
  const content = (
    <div className="flex h-full flex-col justify-between border-r border-zinc-200 bg-white p-4 dark:border-zinc-800/80 dark:bg-surface-900">
      <div>
        <div className="flex items-center gap-2.5 px-2 py-2">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-accent-500 text-white">
            <Music2 className="h-4 w-4" />
          </div>
          <div>
            <div className="text-sm font-semibold text-zinc-900 dark:text-zinc-50">
              TiyaMusic
            </div>
            <div className="flex items-center gap-1 text-[11px] text-zinc-500 dark:text-zinc-400">
              <BarChart3 className="h-3 w-3" /> Analytics
            </div>
          </div>
        </div>

        <nav className="mt-6 space-y-1">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const isActive = active === item.key;
            return (
              <button
                key={item.key}
                onClick={() => {
                  onSelect(item.key);
                  onCloseMobile();
                }}
                className={`flex w-full items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition-colors ${
                  isActive
                    ? 'bg-accent-500/12 text-accent-500 dark:bg-accent-500/15'
                    : 'text-zinc-600 hover:bg-zinc-100 hover:text-zinc-900 dark:text-zinc-400 dark:hover:bg-surface-800 dark:hover:text-zinc-100'
                }`}
              >
                <Icon className="h-4 w-4 shrink-0" />
                <span>{item.label}</span>
              </button>
            );
          })}
        </nav>
      </div>

      <div className="border-t border-zinc-200 pt-4 dark:border-zinc-800">
        <div className="flex items-center justify-between px-2">
          <div className="min-w-0">
            <div className="truncate text-xs font-medium text-zinc-900 dark:text-zinc-100">
              {username}
            </div>
            <div className="text-[11px] text-zinc-500 dark:text-zinc-400">Administrator</div>
          </div>
          <button
            onClick={onLogout}
            title="Sign out"
            className="rounded-lg p-1.5 text-zinc-500 transition hover:bg-zinc-100 hover:text-zinc-900 dark:text-zinc-400 dark:hover:bg-surface-800 dark:hover:text-zinc-100"
          >
            <LogOut className="h-4 w-4" />
          </button>
        </div>
      </div>
    </div>
  );

  return (
    <>
      <aside className="hidden w-60 shrink-0 lg:block">{content}</aside>
      {mobileOpen && (
        <div className="fixed inset-0 z-50 flex lg:hidden">
          <div className="w-64">{content}</div>
          <div className="flex-1 bg-black/50" onClick={onCloseMobile} />
        </div>
      )}
    </>
  );
}
