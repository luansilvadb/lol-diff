// What the in-game screen shows, as its pure helpers hand it to the components.
import type { RuneGuide } from '../../core/engine/runes.ts';
import type { Role } from '../../core/data/types.ts';
import type { LivePlayer } from '../../core/live/types.ts';
import type { TextKey } from '../../core/shared/json.ts';
import type { GameBuild } from './gameModel.ts';

export type LiveData = GameBuild & { guide: RuneGuide };

export type TabId = 'now' | 'build' | 'enemies' | 'teams' | 'charts' | 'runes';

export type TeamSort = 'role' | 'kda' | 'cs' | 'gold';

export interface LiveUi { tab: TabId; focus: string | null; sort: TeamSort }

// An item worth buying: what it still costs and why it is worth it.
export interface Option {
  id: number;
  cost: number;
  missing: number;
  // The biggest part affordable right now, when it is not the whole item.
  buy: { id: number; cost: number } | null;
  reasons: TextKey[];
  // Key stats of a core item, shown when nothing else explains it.
  stats: string[];
}

export interface Advice {
  state: 'starters' | 'item' | 'done';
  main: Option | null;
  others: Option[];
}

export interface BuyStep {
  id: number;
  state: 'owned' | 'next' | 'later';
  cost: number;
  missing: number;
  parts: { id: number; owned: boolean }[];
  reasons: TextKey[];
  stats: string[];
}

export interface LaneRow {
  role: Role | null;
  ally: LivePlayer | null;
  enemy: LivePlayer | null;
}

export interface RuneSlot { id: number; suggestion: number | null }

export interface PageCompare {
  keystone: RuneSlot;
  // The three primary and two secondary runes, in the order the player has them.
  runes: RuneSlot[];
  shards: RuneSlot[];
  // The suggested tree, where the player took another one.
  trees: { primary: number | null; sub: number | null };
  differences: number;
}
