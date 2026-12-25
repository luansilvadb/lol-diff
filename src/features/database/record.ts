// The player's results with a champion, from everything the app learns from (its own records
// and the client's games). Games without a result count in neither side.
import type { LearningEntry } from '../../core/history/types.ts';

export interface ChampionRecord { games: number; wins: number; vsGames: number; vsWins: number }

export function recordFor(entries: LearningEntry[], championId: string, enemyId: string | null = null): ChampionRecord {
  const games = entries.filter((g) => g.championId === championId && g.win !== null);
  const versus = enemyId ? games.filter((g) => g.opponentId === enemyId) : [];
  const won = (list: LearningEntry[]) => list.filter((g) => g.win).length;
  return { games: games.length, wins: won(games), vsGames: versus.length, vsWins: won(versus) };
}
