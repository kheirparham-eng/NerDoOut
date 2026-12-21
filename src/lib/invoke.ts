import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export interface DeckResource {
  id: number;
  name: string;
  description: string | null;
  card_count: number;
  due_count: number;
  new_count: number;
  learning_count: number;
}

export interface CardResource {
  id: number;
  deck_id: number;
  front: string;
  back: string;
  due: string;
  state: number;
}

export interface DueCardResource {
  id: number;
  deck_id: number;
  deck_name: string;
  front: string;
  back: string;
  due: string;
  state: number;
  step: number;
}

export interface DashboardCounts {
  due: number;
  new_: number;
  learning: number;
  total_cards: number;
  total_reviews: number;
}

export interface CreateDeckInput {
  name: string;
  description?: string;
}

export interface CreateCardInput {
  deck_id: number;
  front: string;
  back: string;
}

export interface RecordReviewInput {
  card_id: number;
  rating: number; // 1=again, 2=hard, 3=good, 4=easy
  duration_ms: number;
}

export interface RecordReviewOutput {
  next_difficulty: number;
  next_stability: number;
  interval_days: number;
  due_days: number;
}

export interface SettingsResource {
  daily_new_limit: number;
  daily_review_limit: number;
  desired_retention: number;
  auto_backup_enabled: boolean;
  backup_location: string | null;
  theme: string;
}

export interface DayCount {
  day: string;
  count: number;
}

export interface RatingCount {
  rating: number;
  count: number;
}

export interface StatisticsResource {
  total_cards: number;
  total_reviews: number;
  due_today: number;
  new_cards: number;
  learning: number;
  mature: number;
  young: number;
  avg_interval_days: number;
  reviews_by_day: DayCount[];
  rating_counts: RatingCount[];
}

export interface BackupResource {
  id: number;
  filename: string;
  path: string;
  created_at: string;
  btype: string;
  size_bytes: number;
  checksum: string;
}

/** Generic typed invoke wrapper. */
export async function cmd<T = unknown>(name: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(name, args || {});
}

/** Listen to a Tauri event. */
export function onEvent(event: string, handler: (payload: unknown) => void) {
  return listen(event, handler);
}

export const decks = {
  list: () => cmd<DeckResource[]>('list_decks'),
  create: (input: CreateDeckInput) => cmd<number>('create_deck', { input }),
  rename: (id: number, name: string) => cmd<void>('rename_deck', { input: { id, name } }),
  delete: (id: number) => cmd<void>('delete_deck', { input: { id } }),
  get: (id: number) => cmd<DeckResource | null>('get_deck', { id }),
};

export const cards = {
  list: (deck_id: number) => cmd<CardResource[]>('list_cards', { input: { deck_id } }),
  create: (input: CreateCardInput) => cmd<number>('create_card', { input }),
  update: (id: number, front: string, back: string) =>
    cmd<void>('update_card', { input: { id, front, back } }),
  delete: (id: number) => cmd<void>('delete_card', { input: { id } }),
};

export const study = {
  getDue: (deck_id?: number, limit = 50) =>
    cmd<DueCardResource[]>('get_due_cards', { input: { deck_id, limit } }),
  recordReview: (input: RecordReviewInput) =>
    cmd<RecordReviewOutput>('record_review', { input }),
  dashboardCounts: () => cmd<DashboardCounts>('dashboard_counts'),
};

export const settings = {
  get: () => cmd<SettingsResource>('get_settings'),
  set: (key: string, value: string) => cmd<void>('set_setting', { input: { key, value } }),
};

export const statistics = {
  get: () => cmd<StatisticsResource>('get_statistics'),
};

export const backups = {
  list: () => cmd<BackupResource[]>('list_backups'),
  create: (btype?: string, destination?: string) =>
    cmd<BackupResource>('create_backup', { input: { btype, destination } }),
  restore: (backup_id: number) => cmd<void>('restore_backup', { input: { backup_id } }),
  setLocation: (path: string) => cmd<void>('set_backup_location', { input: { path } }),
};
