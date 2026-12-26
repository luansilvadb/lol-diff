// The moments of one match, as saved (one file per match): all it takes to ask the engine again
// what was asked at each of them, and what it answered. Champions, lanes and sides only — never a
// name, tag or puuid of anyone. The text of a file leaves out what repeats (writeMoments).
import type { Role } from '../../data/types.ts';
import type { HiddenBoots, Objectives, Scores } from '../../live/types.ts';
import type { ItemQuestion } from '../../recommendation/generatedTypes.ts';

// 2: each recommendation keeps the very question its items were worked out from. 3: written as what
// changed from the question before it (writeMoments).
export const MOMENTS_VERSION = 3;
// Of an older file the state of the match and what was told can still be read.
export const READ_VERSIONS: readonly number[] = [1, 2, MOMENTS_VERSION];

export interface MomentPlayer {
  championId: string | null;
  position: Role | null;
  level: number;
  items: number[];
  scores: Scores;
  dead: boolean;
  keystone: number | null;
  // Not in a file of version 1.
  spells?: (number | null)[];
}

export interface MomentMe extends MomentPlayer {
  // Place among the allies, where the request lists the player too.
  slot: number;
  gold: number;
  abilities: Record<string, number>;
  stats: Record<string, number>;
  hiddenBoots: HiddenBoots | null;
  spells: (number | null)[];
  // The whole page, shards included. Not in a file of version 1.
  runes?: number[];
}

// What a request carries besides the match itself; it rarely changes, so it is kept once.
export interface MomentContext {
  release: number | null;
  revision: number | null;
}

// What the screens recommended.
export interface Advised {
  context: number;
  buildGold: number;
  role: Role;
  opponent: number | null;
  order: number[];
  boots: { id: number; upgrade: number | null } | null;
  starting: boolean;
  // What to buy now, as the match view says it and as the widget does.
  now: { state: string; main: { id: number; cost: number; missing: number; buy: number | null } | null; others: number[] };
  next: { id: number; cost: number; buy: number | null } | null;
  // What the items answer, to the minute, the gold and the recommendation before it: asked again
  // over the same database (`context`) it gets the same answer.
  question?: ItemQuestion;
}

export type MomentReason = 'start' | 'resume' | 'items' | 'finished' | 'advice' | 'interval';

export interface MomentState {
  t: number;
  me: MomentMe;
  // The other nine.
  allies: MomentPlayer[];
  enemies: MomentPlayer[];
  objectives: { ally: Objectives; enemy: Objectives };
}

export interface Moment extends MomentState {
  why: MomentReason[];
  // Absent when nothing was asked for this state: the last recommendation before it stayed.
  advice?: Advised;
  // Without advice: the gold of a question asked since that recommendation, which told the same.
  buildGold?: number;
}

export interface MomentsFile {
  version: typeof MOMENTS_VERSION;
  match: {
    startedAt: string;
    // The wall clock (ms) at game time zero: tells the same match apart after the app restarts.
    clock: number;
    duration: number;
    championId: string | null;
    team: string;
    role: Role | null;
    // The game mode's key ('rankedSolo', 'custom', 'practice'…).
    mode: string;
    queueId: number | null;
    short: boolean;
    app: string | null;
    patch: string | null;
    result: string | null;
    // The entry of the history, for a match that went into it.
    historyId: string | null;
  };
  contexts: MomentContext[];
  moments: Moment[];
}
