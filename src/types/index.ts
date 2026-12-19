export type Rating = 1 | 2 | 3 | 4; // 1=again, 2=hard, 3=good, 4=easy

export const RATING_LABELS: Record<Rating, string> = {
  1: 'Again',
  2: 'Hard',
  3: 'Good',
  4: 'Easy',
};

export const RATING_COLORS: Record<Rating, string> = {
  1: 'bg-red-100 text-red-800 border-red-200',
  2: 'bg-amber-100 text-amber-800 border-amber-200',
  3: 'bg-emerald-100 text-emerald-800 border-emerald-200',
  4: 'bg-teal-100 text-teal-800 border-teal-200',
};
