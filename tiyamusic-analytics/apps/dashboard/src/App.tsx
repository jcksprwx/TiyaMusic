import { useEffect, useState } from 'react';
import { Menu, Moon, Sun } from 'lucide-react';
import { apiClient, setCsrfToken } from './api/client';
import { LoginView } from './components/LoginView';
import { NAV_ITEMS, Sidebar, type NavKey } from './components/Sidebar';
import { OverviewPage } from './pages/OverviewPage';
import { LiveUsersPage } from './pages/LiveUsersPage';
import { PlatformsPage } from './pages/PlatformsPage';
import { DailyAnalyticsPage } from './pages/DailyAnalyticsPage';
import { MonthlyAnalyticsPage } from './pages/MonthlyAnalyticsPage';
import { VersionsPage } from './pages/VersionsPage';
import { EventsPage } from './pages/EventsPage';
import { ApiHealthPage } from './pages/ApiHealthPage';
import { SettingsPage } from './pages/SettingsPage';

export function App() {
  const [authState, setAuthState] = useState<'loading' | 'unauthenticated' | 'authenticated'>(
    'loading'
  );
  const [username, setUsername] = useState('');
  const [nav, setNav] = useState<NavKey>('overview');
  const [mobileOpen, setMobileOpen] = useState(false);
  const [darkMode, setDarkMode] = useState(true);

  useEffect(() => {
    document.documentElement.classList.toggle('dark', darkMode);
  }, [darkMode]);

  useEffect(() => {
    void apiClient
      .getMe()
      .then((res) => {
        if (res.authenticated && res.username) {
          if (res.csrfToken) setCsrfToken(res.csrfToken);
          setUsername(res.username);
          setAuthState('authenticated');
        } else {
          setAuthState('unauthenticated');
        }
      })
      .catch(() => setAuthState('unauthenticated'));
  }, []);

  async function handleLogout() {
    try {
      await apiClient.logout();
    } finally {
      setUsername('');
      setAuthState('unauthenticated');
    }
  }

  if (authState === 'loading') {
    return (
      <div className="flex min-h-screen items-center justify-center bg-zinc-50 text-sm text-zinc-500 dark:bg-surface-950">
        Loading TiyaMusic Analytics...
      </div>
    );
  }

  if (authState === 'unauthenticated') {
    return (
      <LoginView
        onSuccess={(user) => {
          setUsername(user);
          setAuthState('authenticated');
        }}
      />
    );
  }

  const currentItem = NAV_ITEMS.find((i) => i.key === nav) ?? NAV_ITEMS[0]!;

  return (
    <div className="flex min-h-screen bg-zinc-50 dark:bg-surface-950">
      <Sidebar
        active={nav}
        onSelect={setNav}
        username={username}
        onLogout={() => void handleLogout()}
        mobileOpen={mobileOpen}
        onCloseMobile={() => setMobileOpen(false)}
      />

      <div className="flex min-w-0 flex-1 flex-col">
        <header className="flex h-14 items-center justify-between border-b border-zinc-200 bg-white px-4 lg:px-8 dark:border-zinc-800/80 dark:bg-surface-900">
          <div className="flex items-center gap-3">
            <button
              onClick={() => setMobileOpen(true)}
              className="rounded-lg p-1.5 text-zinc-500 hover:bg-zinc-100 lg:hidden dark:hover:bg-surface-800"
            >
              <Menu className="h-5 w-5" />
            </button>
            <h2 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
              {currentItem.label}
            </h2>
          </div>

          <button
            onClick={() => setDarkMode((d) => !d)}
            title={darkMode ? 'Switch to light mode' : 'Switch to dark mode'}
            className="rounded-lg border border-zinc-200 p-1.5 text-zinc-600 transition hover:bg-zinc-100 dark:border-zinc-800 dark:text-zinc-300 dark:hover:bg-surface-800"
          >
            {darkMode ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
          </button>
        </header>

        <main className="flex-1 p-4 lg:p-8">
          {nav === 'overview' && <OverviewPage />}
          {nav === 'live' && <LiveUsersPage />}
          {nav === 'platforms' && <PlatformsPage />}
          {nav === 'daily' && <DailyAnalyticsPage />}
          {nav === 'monthly' && <MonthlyAnalyticsPage />}
          {nav === 'versions' && <VersionsPage />}
          {nav === 'events' && <EventsPage />}
          {nav === 'health' && <ApiHealthPage />}
          {nav === 'settings' && <SettingsPage />}
        </main>
      </div>
    </div>
  );
}
