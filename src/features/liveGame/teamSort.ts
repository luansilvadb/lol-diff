// Ordering and totals of the teams table.
import { byLane } from './laneRows.ts';
import type { LivePlayer } from '../../core/live/types.ts';
import type { TeamSort } from './types.ts';

const kdaOf = (p: LivePlayer) => (p.scores.kills + p.scores.assists) / Math.max(1, p.scores.deaths);

export function sortPlayers(players: LivePlayer[], sort: TeamSort): LivePlayer[] {
  if (sort === 'gold') return [...players].sort((a, b) => b.itemGold - a.itemGold);
  if (sort === 'kda') return [...players].sort((a, b) => kdaOf(b) - kdaOf(a));
  if (sort === 'cs') return [...players].sort((a, b) => b.scores.creepScore - a.scores.creepScore);
  return byLane(players);
}

export function teamTotals(players: LivePlayer[]) {
  const sum = (f: (p: LivePlayer) => number) => players.reduce((s, p) => s + f(p), 0);
  return {
    kills: sum((p) => p.scores.kills), deaths: sum((p) => p.scores.deaths), assists: sum((p) => p.scores.assists),
    creepScore: sum((p) => p.scores.creepScore), itemGold: sum((p) => p.itemGold),
  };
}
