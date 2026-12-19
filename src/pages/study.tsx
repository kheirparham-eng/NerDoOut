import { useCallback, useEffect, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { CheckCircle2 } from 'lucide-react';
import { study } from '@/lib/invoke';
import { RichText } from '@/components/rich-text';
import { Rating, RATING_LABELS, RATING_COLORS } from '@/types';
import { cn } from '@/lib/utils';

const RATINGS: Rating[] = [1, 2, 3, 4];

interface StudyPageProps {
  deckId?: number;
}

export default function StudyPage({ deckId }: StudyPageProps) {
  const [cards, setCards] = useState<any[]>([]);
  const [index, setIndex] = useState(0);
  const [revealed, setRevealed] = useState(false);
  const [rating, setRating] = useState<Rating | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [done, setDone] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const startTimeRef = useRef<number>(0);

  const currentCard = cards[index];

  const load = useCallback(async () => {
    setError(null);
    setDone(false);
    setRevealed(false);
    setRating(null);
    try {
      const due = await study.getDue(deckId, 100);
      setCards(due);
      setIndex(0);
      startTimeRef.current = Date.now();
    } catch (e: unknown) {
      const message = e instanceof Error ? e.message : 'Failed to load cards for review.';
      setError(message);
    }
  }, [deckId]);

  useEffect(() => {
    load();
  }, [load]);

  const submit = useCallback(async (r: Rating) => {
    if (submitting || !currentCard) return;
    setRating(r);
    setSubmitting(true);
    try {
      const duration = Date.now() - startTimeRef.current;
      await study.recordReview({
        card_id: currentCard.id,
        rating: r,
        duration_ms: duration,
      });
      if (index + 1 < cards.length) {
        setIndex((prev) => prev + 1);
        setRevealed(false);
        setRating(null);
        startTimeRef.current = Date.now();
      } else {
        setDone(true);
      }
    } catch (e: unknown) {
      const message = e instanceof Error ? e.message : 'Failed to record review.';
      setError(message);
    } finally {
      setSubmitting(false);
    }
  }, [submitting, currentCard, index, cards.length]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (done) return;
      if (e.key === 'Escape') {
        window.location.href = '/';
        return;
      }
      if (!revealed) {
        if (e.key === ' ' || e.key === 'Enter') {
          e.preventDefault();
          setRevealed(true);
          startTimeRef.current = Date.now();
        }
        return;
      }
      if (e.key === '1') submit(1);
      else if (e.key === '2') submit(2);
      else if (e.key === '3') submit(3);
      else if (e.key === '4') submit(4);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [revealed, done, submit]);

  const progress = cards.length > 0 ? ((index + 1) / cards.length) * 100 : 0;

  if (error) {
    return (
      <div className="p-6 text-center">
        <div className="rounded-xl border border-red-200 bg-red-50 p-6 text-red-800 inline-block">
          {error}
        </div>
        <div className="mt-4">
          <Button onClick={() => (window.location.href = '/')}>Back to home</Button>
        </div>
      </div>
    );
  }

  if (done) {
    return (
      <div className="flex flex-col items-center justify-center h-full text-center p-6">
        <div className="w-16 h-16 rounded-full bg-emerald-100 flex items-center justify-center text-emerald-600 mb-4">
          <CheckCircle2 size={32} />
        </div>
        <h2 className="text-2xl font-bold">Session complete</h2>
        <p className="text-muted-foreground mt-2">
          You reviewed {cards.length} card{cards.length !== 1 ? 's' : ''}.
        </p>
        <div className="mt-6">
          <Button onClick={() => (window.location.href = '/')}>Back to home</Button>
        </div>
      </div>
    );
  }

  if (cards.length === 0) {
    return (
      <div className="flex flex-col items-center justify-center h-full text-center p-6">
        <h2 className="text-2xl font-bold">Nothing due</h2>
        <p className="text-muted-foreground mt-2">
          All caught up. Come back later for more reviews.
        </p>
        <div className="mt-6">
          <Button onClick={() => (window.location.href = '/')}>Back to home</Button>
        </div>
      </div>
    );
  }

  const card = currentCard;

  return (
    <div className="max-w-2xl mx-auto p-6">
      <div className="flex items-center justify-between mb-6">
        <div>
          <p className="text-sm text-muted-foreground">
            Card {index + 1} of {cards.length}
          </p>
          <p className="text-sm font-medium">{card.deck_name}</p>
        </div>
        <div className="text-right">
          <Badge variant="outline" className="text-xs">
            {revealed ? 'Answer shown' : 'Front'}
          </Badge>
        </div>
      </div>

      <div className="w-full bg-[#e2e8f0] rounded-md h-2 mb-6 overflow-hidden">
        <div
          className="h-full bg-[#0f766e] transition-all duration-300"
          style={{ width: `${progress}%` }}
        />
      </div>

      <Card className="min-h-[300px] flex flex-col relative">
        <CardHeader>
          <CardTitle className="text-lg">{revealed ? 'Back' : 'Front'}</CardTitle>
        </CardHeader>
        <CardContent className="flex-1 flex flex-col justify-center items-center p-8 text-center">
          <RichText text={revealed ? card.back : card.front} />
        </CardContent>

        {!revealed ? (
          <CardFooter className="pt-6">
            <Button
              onClick={() => {
                setRevealed(true);
                startTimeRef.current = Date.now();
              }}
              className="w-full py-3 text-lg"
              disabled={submitting}
            >
              Show Answer
              <span className="ml-2 text-sm font-normal">(Space)</span>
            </Button>
          </CardFooter>
        ) : (
          <CardFooter className="pt-6 flex-col items-stretch">
            <p className="text-center text-sm text-muted-foreground mb-4">
              How well did you remember?
            </p>
            <div className="grid grid-cols-2 gap-3 w-full">
              {RATINGS.map((r) => (
                <RatingButton
                  key={r}
                  r={r}
                  isSelected={rating === r}
                  onSubmit={submit}
                  disabled={submitting}
                />
              ))}
            </div>
          </CardFooter>
        )}
      </Card>

      <div className="mt-4 text-xs text-muted-foreground text-center">
        Press <kbd className="border rounded px-1">Esc</kbd> to exit study mode.
      </div>
    </div>
  );
}

function RatingButton({
  r,
  isSelected,
  onSubmit,
  disabled,
}: {
  r: Rating;
  isSelected: boolean;
  onSubmit: (r: Rating) => void;
  disabled: boolean;
}) {
  const base = 'py-3 text-lg font-medium';
  const selected = 'bg-[#0f766e] text-white border-transparent';
  const unselected = cn(
    RATING_COLORS[r],
    'hover:bg-[#0f766e]/10'
  );
  return (
    <Button
      onClick={() => onSubmit(r)}
      variant="outline"
      className={cn(base, isSelected ? selected : unselected)}
      disabled={disabled}
    >
      {RATING_LABELS[r]}
      <span className="ml-2 text-xs font-normal opacity-70">{r}</span>
    </Button>
  );
}
