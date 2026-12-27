// What changed in confidence between the last two readings.
import type { ProgressReading } from '../../core/data/types.ts';
import { confidenceOf } from './confidence.ts';
import { laneIn, standings, type Champion, type Standing } from './standings.ts';
import { edgeOf, runeEdgeOf, verdictOf } from './verdict.ts';

export interface Move {
  standing: Standing;
  from: number | null;
  to: number | null;
}

function moveOf(standing: Standing, previous?: ProgressReading): Move {
  const lane = previous ? laneIn(previous, standing.id, standing.role) : null;
  const from = confidenceOf(verdictOf(lane), edgeOf(lane), runeEdgeOf(lane));
  return { standing, from, to: standing.confidence };
}

const weight = ({ from, to }: Move) => from === null || to === null ? 1 : 2;
const change = ({ from, to }: Move) => Math.abs((to ?? 0) - (from ?? 0));

export function movesOf(champions: Champion[], readings: readonly ProgressReading[], limit = 5): Move[] | null {
  const [previous, latest] = readings.slice(-2);
  if (!latest) return null;
  return standings(champions, latest)
    .map((one) => moveOf(one, previous))
    .filter(({ from, to }) => from !== to)
    .sort((a, b) => weight(b) - weight(a) || change(b) - change(a) || a.standing.name.localeCompare(b.standing.name))
    .slice(0, limit);
}
