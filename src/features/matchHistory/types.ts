// Types shared by the match history's components and hooks.
import type { Role } from '../../core/data/types.ts';
import type { Rank } from '../../core/lcu/types.ts';
import type { Scores } from '../../core/live/types.ts';

// The views of the History screen; the keys are the ones the view memory holds.
export const HISTORY_TABS = ['matches', 'overview', 'champions', 'learning'] as const;
export type HistoryTab = (typeof HISTORY_TABS)[number];

// A player of a live or past match, as the player sheet takes them. Rank and item gold are
// optional because a past match has neither.
export interface SheetPlayer {
  puuid: string | null;
  name: string;
  championId: string | null;
  position: Role | null;
  rank?: Rank | null;
  level: number;
  items: number[];
  scores: Scores;
  spells: (number | null)[];
  keystone: number | null;
  itemGold?: number;
}
