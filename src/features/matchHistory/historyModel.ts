// Helpers of the history views: game types in display order and the player's record with a
// champion (from the matches the app recorded).
import type { HistoryEntry } from '../../core/history/types.ts';

export const QUEUE_TYPES = ['solo', 'flex', 'normal', 'clash', 'aram', 'arena', 'bots', 'rotating', 'custom'];

export interface ChampionRecord { wins: number; games: number; vsWins: number; vsGames: number }

// Wins and games with a champion, overall and against one lane opponent.
export function recordOf(history: HistoryEntry[], championId: string | null, enemyId: string | null = null): ChampionRecord {
  const games = (history || []).filter((g) => g.championId === championId);
  const vs = enemyId ? games.filter((g) => g.opponentId === enemyId) : [];
  return { wins: games.filter((g) => g.win).length, games: games.length, vsWins: vs.filter((g) => g.win).length, vsGames: vs.length };
}
