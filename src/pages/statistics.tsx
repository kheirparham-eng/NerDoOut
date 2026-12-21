import { useEffect, useState } from 'react';
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from '@/components/ui/card';
import { statistics } from '@/lib/invoke';
import type { StatisticsResource } from '@/lib/invoke';
import { RATING_LABELS, type Rating } from '@/types';

const RATING_ORDER: readonly Rating[] = [1, 2, 3, 4];

/** Solid bar colors per rating (RATING_COLORS are badge styles, too pale for bars). */
const RATING_BARS: Record<Rating, string> = {
  1: 'bg-red-500',
  2: 'bg-amber-500',
  3: 'bg-emerald-500',
  4: 'bg-teal-500',
};

export default function StatisticsPage() {
  const [s, setS] = useState<StatisticsResource | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    statistics
      .get()
      .then(setS)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  if (error) {
    return (
      <div className="p-8 text-sm text-destructive">Failed to load statistics: {error}</div>
    );
  }
  if (!s) {
    return <div className="p-8 text-sm text-muted-foreground">Loading statistics…</div>;
  }

  const totalRatings = s.rating_counts.reduce((a, r) => a + r.count, 0);
  const maxDayCount = Math.max(1, ...s.reviews_by_day.map((d) => d.count));
  const maturePct = s.total_cards > 0 ? Math.round((s.mature / s.total_cards) * 100) : 0;

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Statistics</h1>
        <p className="text-sm text-muted-foreground">
          Your study history across all decks.
        </p>
      </div>

      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <StatCard title="Total reviews" value={s.total_reviews.toLocaleString()} />
        <StatCard title="Cards due today" value={s.due_today.toLocaleString()} />
        <StatCard title="Average interval" value={`${s.avg_interval_days.toFixed(1)} d`} />
        <StatCard title="Mature cards" value={`${s.mature} (${maturePct}%)`} />
      </div>

      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <StatCard title="Total cards" value={s.total_cards.toLocaleString()} />
        <StatCard title="New cards" value={s.new_cards.toLocaleString()} />
        <StatCard title="Learning" value={s.learning.toLocaleString()} />
        <StatCard title="Young cards" value={s.young.toLocaleString()} />
      </div>

      <Card>
        <CardHeader>
          <CardTitle>Reviews per day</CardTitle>
          <CardDescription>Last 30 days (days without reviews omitted)</CardDescription>
        </CardHeader>
        <CardContent>
          {s.reviews_by_day.length === 0 ? (
            <p className="text-sm text-muted-foreground">
              No reviews in the last 30 days yet.
            </p>
          ) : (
            <div className="flex h-40 items-end gap-1">
              {s.reviews_by_day.map((d) => (
                <div key={d.day} className="group relative flex-1">
                  <div
                    className="w-full rounded-t bg-primary/70 transition-colors group-hover:bg-primary"
                    style={{ height: `${Math.max(4, (d.count / maxDayCount) * 150)}px` }}
                    title={`${d.day}: ${d.count} reviews`}
                  />
                </div>
              ))}
            </div>
          )}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Rating distribution</CardTitle>
          <CardDescription>
            {totalRatings === 0
              ? 'No reviews recorded yet'
              : `${totalRatings.toLocaleString()} reviews total`}
          </CardDescription>
        </CardHeader>
        <CardContent>
          {totalRatings === 0 ? (
            <p className="text-sm text-muted-foreground">Study a deck to see ratings.</p>
          ) : (
            <div className="space-y-3">
              {RATING_ORDER.map((r) => {
                const entry = s.rating_counts.find((x) => x.rating === r);
                const count = entry?.count ?? 0;
                const pct = Math.round((count / totalRatings) * 100);
                return (
                  <div key={r} className="flex items-center gap-3">
                    <span className="w-16 shrink-0 text-sm">{RATING_LABELS[r]}</span>
                    <div className="h-3 flex-1 overflow-hidden rounded-full bg-muted">
                      <div
                        className={RATING_BARS[r]}
                        style={{ width: `${pct}%`, height: '100%' }}
                      />
                    </div>
                    <span className="w-20 shrink-0 text-right text-sm tabular-nums text-muted-foreground">
                      {count.toLocaleString()} ({pct}%)
                    </span>
                  </div>
                );
              })}
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}

function StatCard({ title, value }: { title: string; value: string }) {
  return (
    <Card>
      <CardHeader className="pb-2">
        <CardDescription>{title}</CardDescription>
        <CardTitle className="text-2xl tabular-nums">{value}</CardTitle>
      </CardHeader>
    </Card>
  );
}
