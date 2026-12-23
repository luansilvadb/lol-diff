// The series and marked events of the match's charts. The timeline is sampled every few seconds,
// so the current instant is added as its last point: the charts and the header then agree.
import type { FeedEvent, LivePlayer, PlayingGame } from '../../core/live/types.ts';

export interface MatchSeries {
  t: number[];
  ally: number[];
  enemy: number[];
  lead: number[];
  allyKills: number[];
  enemyKills: number[];
}

const MARKED = ['dragons', 'barons', 'heralds', 'atakhan', 'inhibs'];

export const itemGoldOf = (players: LivePlayer[]) => players.reduce((s, p) => s + p.itemGold, 0);

export function matchSeries(game: PlayingGame): MatchSeries {
  const now = {
    t: game.gameTime, ally: itemGoldOf(game.allies), enemy: itemGoldOf(game.enemies),
    allyKills: game.objectives.ally.kills, enemyKills: game.objectives.enemy.kills,
  };
  const points = [...(game.timeline || []).filter((p) => p.t < now.t), now];
  return {
    t: points.map((p) => p.t),
    ally: points.map((p) => p.ally),
    enemy: points.map((p) => p.enemy),
    lead: points.map((p) => p.ally - p.enemy),
    allyKills: points.map((p) => p.allyKills),
    enemyKills: points.map((p) => p.enemyKills),
  };
}

// The largest and smallest lead reached, with where it happened.
export function extremes(lead: number[]): { max: number; min: number; maxAt: number; minAt: number } {
  const max = Math.max(0, ...lead);
  const min = Math.min(0, ...lead);
  return { max, min, maxAt: Math.max(0, lead.indexOf(max)), minAt: Math.max(0, lead.indexOf(min)) };
}

// Objectives worth a line on the chart, oldest first, inside the charted time.
export const markedEvents = (feed: FeedEvent[], from: number, to: number) =>
  feed.filter((e) => MARKED.includes(e.type) && e.t >= from && e.t <= to).sort((a, b) => a.t - b.t);
