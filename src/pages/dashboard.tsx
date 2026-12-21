import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { study, decks } from '@/lib/invoke';
import { navigate } from '@/lib/nav';
import { format } from 'date-fns';
import { cn } from '@/lib/utils';

interface DashboardCounts {
  due: number;
  new_: number;
  learning: number;
  total_cards: number;
  total_reviews: number;
}

export default function Dashboard() {
  const [counts, setCounts] = useState<DashboardCounts | null>(null);
  const [recentDecks, setRecentDecks] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const today = format(new Date(), 'EEEE, MMMM d, yyyy');

  useEffect(() => {
    let mounted = true;
    Promise.all([
      study.dashboardCounts().then((r) => { if (mounted) setCounts(r); }),
      decks.list().then((r) => { if (mounted) setRecentDecks(r.slice(0, 5)); }),
    ]).finally(() => { if (mounted) setLoading(false); });
    return () => { mounted = false; };
  }, []);

  if (loading) {
    return (
      <div className="p-6">
        <div className="flex items-center gap-2 text-muted-foreground">Loading…</div>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      {/* Welcome header */}
      <div className="flex flex-col lg:flex-row lg:items-end lg:justify-between gap-4">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Welcome back.</h1>
          <p className="text-muted-foreground mt-1">{today}</p>
        </div>
        <Button
          onClick={() => {
            navigate('/study');
          }}
          className="px-6 py-2.5 text-lg"
        >
          Start Review
        </Button>
      </div>

      {/* Stat cards */}
      <div className="grid gap-4 md:grid-cols-4">
        <StatCard
          title="Due Cards"
          value={counts?.due ?? 0}
          subtitle="Ready for review now"
          accent="bg-amber-50 text-amber-900 border-amber-100"
        />
        <StatCard
          title="New Cards"
          value={counts?.new_ ?? 0}
          subtitle="Waiting to be learned"
          accent="bg-blue-50 text-blue-900 border-blue-100"
        />
        <StatCard
          title="Learning"
          value={counts?.learning ?? 0}
          subtitle="In progress today"
          accent="bg-teal-50 text-teal-900 border-teal-100"
        />
        <StatCard
          title="Total Cards"
          value={counts?.total_cards ?? 0}
          subtitle="Across all decks"
          accent="bg-slate-50 text-slate-900 border-slate-100"
        />
      </div>

      <div className="grid gap-6 lg:grid-cols-12">
        {/* Daily activity chart */}
        <div className="lg:col-span-7">
          <Card>
            <CardHeader>
              <CardTitle>Daily study activity</CardTitle>
              <CardDescription>Reviews over the last 7 days</CardDescription>
            </CardHeader>
            <CardContent className="p-0">
              <ActivityChart />
            </CardContent>
          </Card>
        </div>

        {/* Recent decks */}
        <div className="lg:col-span-5">
          <Card>
            <CardHeader className="flex flex-row items-center justify-between pb-2">
              <CardTitle>Recent decks</CardTitle>
              <CardDescription className="ml-auto text-xs">Quick access</CardDescription>
            </CardHeader>
            <CardContent>
              <div className="space-y-3">
                {recentDecks.length === 0 ? (
                  <div className="text-center py-8 text-muted-foreground">
                    No decks yet. <span className="font-medium">Create your first deck.</span>
                  </div>
                ) : (
                  recentDecks.map((d) => (
                    <div
                      key={d.id}
                      onClick={() => (navigate(`/decks/${d.id}`))}
                      className="flex items-center justify-between p-3 rounded-lg border border-input hover:bg-muted/50 cursor-pointer transition-colors group"
                    >
                      <div className="flex-1">
                        <div className="font-medium text-foreground">{d.name}</div>
                        <div className="text-xs text-muted-foreground">
                          {d.card_count ?? 0} cards
                          {d.due_count && d.due_count > 0 ? ` · ${d.due_count} due` : ''}
                        </div>
                      </div>
                      <ChevronRightSize className="text-muted-foreground group-hover:text-primary" size={16} strokeWidth={2} />
                    </div>
                  ))
                )}
              </div>
            </CardContent>
          </Card>
        </div>
      </div>
    </div>
  );
}

function StatCard({
  title,
  value,
  subtitle,
  accent,
}: {
  title: string;
  value: number;
  subtitle: string;
  accent: string;
}) {
  return (
    <Card className={accent}>
      <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
        <CardTitle className="text-sm font-medium">{title}</CardTitle>
        <div className="text-2xl font-bold">{value}</div>
      </CardHeader>
      <CardDescription className="text-xs">{subtitle}</CardDescription>
    </Card>
  );
}

function ActivityChart() {
  // Simple placeholder bar chart; replace with real review-by-day data.
  const labels = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
  // maxBarHeight reserved for real data scaling.

  return (
    <div className="flex w-full items-end justify-between h-48 px-4 py-2 gap-2">
      {labels.map((label) => {
        const height = 20; // placeholder until stats endpoint is wired
        return (
          <div key={label} className="flex flex-col items-center gap-1.5">
            <div
              className={cn(
                'w-full rounded-t-sm bg-primary transition-all duration-500',
                height > 0 ? 'hover:bg-primary/80' : 'opacity-20',
              )}
              style={{ height: `${height}px` }}
            />
            <span className="text-[10px] text-muted-foreground">{label}</span>
          </div>
        );
      })}
    </div>
  );
}

function ChevronRightSize({ className, size, strokeWidth }: any) {
  return (
    <svg
      className={className}
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <polyline points="9 18 15 12 9 6" />
    </svg>
  );
}
