// The match opened from a list, kept as its id: the client's game and the app's record of it are
// looked up again on every render, as a sync may complete them.
import { RIFT } from '../../core/matches/gameRows.ts';
import type { HistoryEntry } from '../../core/history/types.ts';
import type { CompactGame } from '../../core/matches/types.ts';

export interface FoundMatch { game: CompactGame | null; record: HistoryEntry | null }

export function findMatch(id: string | null, games: CompactGame[], history: HistoryEntry[]): FoundMatch | null {
  if (id === null) return null;
  const game = games.find((g) => String(g.id) === id) ?? null;
  const record = history.find((h) => String(h.id) === id) ?? null;
  return game || record ? { game, record } : null;
}

// Outside Summoner's Rift the client still reports lanes for the players, which would give a role
// and a lane opponent to a mode that has neither. hooks/useGameDetails applies it for both match
// screens.
export function withoutRoles(game: CompactGame): CompactGame {
  if (RIFT.includes(game.type)) return game;
  return { ...game, players: game.players.map((p) => ({ ...p, pos: null })) };
}
