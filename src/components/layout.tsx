import * as React from 'react';
import { Home, BookOpen, BarChart3, Settings } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';

interface LayoutProps {
  children: React.ReactNode;
}

const NAV_ITEMS: Array<{
  key: string;
  label: string;
  icon: React.ElementType;
  href: string;
}> = [
  { key: 'home', label: 'Home', icon: Home, href: '/' },
  { key: 'decks', label: 'Decks', icon: BookOpen, href: '/decks' },
  { key: 'statistics', label: 'Statistics', icon: BarChart3, href: '/statistics' },
  { key: 'settings', label: 'Settings', icon: Settings, href: '/settings' },
];

export function Layout({ children }: LayoutProps) {
  const [pathname, setPathname] = React.useState<string>(window.location.pathname);
  const [active, setActive] = React.useState<string>('home');

  React.useEffect(() => {
    const sync = () => {
      setPathname(window.location.pathname);
    };
    window.addEventListener('popstate', sync);
    window.addEventListener('routechange', sync);
    return () => {
      window.removeEventListener('popstate', sync);
      window.removeEventListener('routechange', sync);
    };
  }, []);

  React.useEffect(() => {
    const match = NAV_ITEMS.find((i) => pathname === i.href) || NAV_ITEMS[0];
    setActive(match.key);
  }, [pathname]);

  const navigate = (href: string) => {
    if (href === window.location.pathname) return;
    window.history.pushState({}, '', href);
    window.dispatchEvent(new Event('routechange'));
    setPathname(href);
    setActive(
      NAV_ITEMS.find((i) => i.href === href)?.key || 'home',
    );
  };

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-[#ffffff] text-[hsl(var(--foreground))]">
      {/* Top app bar (minimal) */}
      <header className="flex h-12 items-center justify-between gap-4 border-b border-[#e2e8f0] bg-[#f8fafc]/50 px-4 shrink-0">
        <div className="flex items-center gap-2">
          <div className="h-6 w-6 rounded-md bg-[#0f766e] flex items-center justify-center text-[10px] font-bold text-white">
            N
          </div>
          <span className="font-semibold tracking-tight text-sm">NerDOut</span>
        </div>
        <div className="ml-auto h-6 w-px border-[#e2e8f0]" />
      </header>

      <div className="flex-1 flex overflow-hidden">
        {/* Sidebar */}
        <aside className="flex-none w-64 border-r border-[#e2e8f0] bg-[#ffffff] flex-col">
          <div className="flex-1 overflow-y-auto">
            <nav className="space-y-1 p-4">
              {NAV_ITEMS.map((item) => {
                const ActiveIcon = item.icon;
                const isActive = active === item.key;
                return (
                  <Button
                    key={item.key}
                    variant="ghost"
                    size="sm"
                    onClick={() => navigate(item.href)}
                    className={cn(
                      'w-full justify-start text-left border-transparent',
                      isActive
                        ? 'bg-[#eef2f7] text-[#0f766e] font-medium border-l-2 border-[#0f766e]'
                        : 'hover:bg-[#f1f5f9] text-[#475569]',
                    )}
                  >
                    <ActiveIcon className="mr-3 h-4 w-4 shrink-0" />
                    {item.label}
                  </Button>
                );
              })}
            </nav>
            <div className="mt-8 p-4 border-t border-[#e2e8f0]">
              <div className="text-xs font-medium text-muted-foreground mb-2">Version</div>
              <div className="text-xs text-muted-foreground">0.1.0</div>
            </div>
          </div>
        </aside>

        {/* Main content */}
        <main className="flex-1 overflow-y-auto bg-[#ffffff]">
          <div className="p-6">{children}</div>
        </main>
      </div>
    </div>
  );
}
