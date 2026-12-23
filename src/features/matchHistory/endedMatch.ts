// The match that has just ended, and how to tell its data apart from that of the others: what the
// client lists and what the app recorded may both be of the match before it for a while.
import type { HistoryEntry } from '../../core/history/types.ts';
import type { CompactGame } from '../../core/matches/types.ts';
import type { MatchRowData } from './matchList.ts';

export interface EndedMatch {
  // From the gameflow session: the id the client lists it under. Null when it did not say.
  gameId: string | null;
  // The app's own record of it, once saved.
  recordId: string | null;
  // The client keeps no history of it (Practice Tool, TFT).
  unlisted: boolean;
  // When it ended.
  at: number;
}

// Phases right after a match.
export const ENDING = ['WaitingForStats', 'PreEndOfGame', 'EndOfGame'];
// A listed game that ended this recently is the one that just finished.
export const JUST_ENDED_MS = 5 * 60_000;
// The app's own record starts after the loading screen, the client's when the game is created.
const SAME_START_MS = 10 * 60_000;
// The record keeps the last length the game reported, a few seconds short at most.
const SAME_LENGTH_S = 2 * 60;

export const endOf = (g: CompactGame) => g.created + g.duration * 1000;

export function sameMatch({ g, p }: MatchRowData, record: HistoryEntry): boolean {
  if (String(g.id) === record.id) return true;
  // The app files a match under the game's id, or under its own start time without the
  // end-of-game figures: any other number is another game's id.
  if (/^\d+$/.test(record.id) && record.id !== String(Date.parse(record.date))) return false;
  // A remake and the match after it start minutes apart, but differ in length or champion.
  return Math.abs(Date.parse(record.date) - g.created) < SAME_START_MS
    && Math.abs(g.duration - record.duration) <= SAME_LENGTH_S
    && (!record.championId || !p.champ || record.championId === p.champ);
}

// What has arrived of the ended match; `rows` newest first.
export function ownData(ended: EndedMatch, rows: MatchRowData[], history: HistoryEntry[]) {
  const record = history.find((r) => r.id === ended.recordId || r.id === ended.gameId) ?? null;
  const named = rows.find((row) => String(row.g.id) === ended.gameId || (record !== null && sameMatch(row, record)));
  // With nothing naming the match, only a game that ended with it can be it.
  const recent = !ended.gameId && !record ? rows.find((row) => endOf(row.g) > ended.at - JUST_ENDED_MS) : undefined;
  const row = named ?? recent ?? null;
  return { row, record: record ?? (row ? history.find((r) => sameMatch(row, r)) ?? null : null) };
}
