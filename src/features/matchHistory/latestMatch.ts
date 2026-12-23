// The account's most recent match, for the post-game screen: as the client lists it, as the app
// recorded it, or both. The client lists a game some seconds after it ends, so right then there is
// only the record, or nothing yet (`pending` says the rest is still expected): the newest listed
// game is the one before it, and is never given in its place.
import type { HistoryEntry } from '../../core/history/types.ts';
import type { CompactGame, CompactPlayer } from '../../core/matches/types.ts';
import { ENDING, JUST_ENDED_MS, endOf, ownData, sameMatch, type EndedMatch } from './endedMatch.ts';
import { accountRows, type MatchRowData } from './matchList.ts';

export interface LatestMatch {
  game: CompactGame | null;
  player: CompactPlayer | null;
  // The app's own record of the same match, when it followed it.
  record: HistoryEntry | null;
  pending: boolean;
  // The match just played is in no history: there will be nothing of it to show.
  noSummary?: boolean;
}

// After this the client is not going to list a game any more: stop waiting for it.
const GIVE_UP_MS = 30 * 60_000;

const listed = (row: MatchRowData | null, record: HistoryEntry | null): LatestMatch =>
  ({ game: row?.g ?? null, player: row?.p ?? null, record, pending: false });

// Whatever is newest. `ending`: a match is just over, so only what ended just now can be it.
function newestMatch(rows: MatchRowData[], history: HistoryEntry[], ending: boolean, now: number): LatestMatch {
  const newest = rows[0] ?? null;
  const justNow = (end: number) => now - end < JUST_ENDED_MS;
  const recorded = history[0] ?? null;
  if (recorded && Date.parse(recorded.date) > (newest?.g.created ?? 0) && !rows.some((row) => sameMatch(row, recorded))) {
    const end = Date.parse(recorded.date) + recorded.duration * 1000;
    if (!ending || justNow(end)) return { game: null, player: null, record: recorded, pending: now - end < GIVE_UP_MS };
  }
  if (ending && !(newest && justNow(endOf(newest.g)))) return { game: null, player: null, record: null, pending: true };
  return listed(newest, newest ? history.find((r) => sameMatch(newest, r)) ?? null : null);
}

// `ended`: the match the app saw end (MatchWait), when it did.
export function latestMatch(games: CompactGame[], history: HistoryEntry[], puuid: string | null | undefined, phase: string, now: number, ended: EndedMatch | null = null): LatestMatch {
  const rows = accountRows(games, puuid).sort((a, b) => b.g.created - a.g.created);
  if (ended) {
    const own = ownData(ended, rows, history);
    // A game newer than that one was played elsewhere since: it is the last one now.
    if (own.row && own.row === rows[0]) return listed(own.row, own.record);
    if (!own.row && ended.unlisted && now - ended.at < JUST_ENDED_MS) return { ...listed(null, null), noSummary: true };
    if (!own.row && !ended.unlisted && now - ended.at < GIVE_UP_MS) return { game: null, player: null, record: own.record, pending: true };
  }
  return newestMatch(rows, history, !ended && ENDING.includes(phase), now);
}
