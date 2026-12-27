// What the in-game screen shows, as its pure helpers hand it to the components.
import type { Role } from '../../core/data/types.ts';
import type { LivePlayer, PlayingGame } from '../../core/live/types.ts';
import type { OnAir } from './gameModel.ts';

// What a tab about the build draws from: the match, and the build as far as it was worked out.
export interface TabProps extends Pick<OnAir, 'opp' | 'data' | 'found'> { game: PlayingGame }

export type TabId = 'now' | 'build' | 'enemies' | 'teams' | 'charts' | 'runes';

export type TeamSort = 'role' | 'kda' | 'cs' | 'gold';

export interface LiveUi { tab: TabId; focus: string | null; sort: TeamSort }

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
