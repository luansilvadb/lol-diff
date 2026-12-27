// What changed between the last two readings.
import type { ProgressReading, Verdict } from '../../core/data/types.ts';
import { laneIn, standings, type Champion, type Standing } from './standings.ts';
import { edgeOf, verdictOf } from './verdict.ts';

export interface Move {
  standing: Standing;
  before: Verdict;
  // Wins in 100 won or lost since, to one decimal. Null when one of the two had no answer: the
  // number of who is still being measured is no starting point.
  by: number | null;
}

// Under this many wins in 100 it is written as nothing.
const SMALLEST = 0.1;

function moveOf(standing: Standing, previous: ProgressReading): Move {
  const lane = laneIn(previous, standing.id, standing.role);
  const before = verdictOf(lane);
  const [was, is] = [edgeOf(lane), edgeOf(standing.lane)];
  const known = was && is && before !== 'measuring' && standing.verdict !== 'measuring';
  return { standing, before, by: known ? Math.round((is.wins - was.wins) * 10) / 10 : null };
}

// Another verdict comes first, gained or lost alike, then an answer that was not there or no longer
// is, then the same verdict with another number.
function weight({ standing, before, by }: Move): number {
  if (standing.verdict === before) return 0;
  return by === null ? 1 : 2;
}

// Null until there are two readings to compare.
export function movesOf(champions: Champion[], readings: readonly ProgressReading[], limit = 5): Move[] | null {
  const [previous, latest] = readings.slice(-2);
  if (!latest) return null;
  return standings(champions, latest)
    .map((one) => moveOf(one, previous))
    .filter((move) => weight(move) > 0 || Math.abs(move.by ?? 0) >= SMALLEST)
    .sort((a, b) => weight(b) - weight(a) || Math.abs(b.by ?? 0) - Math.abs(a.by ?? 0) || a.standing.name.localeCompare(b.standing.name))
    .slice(0, limit);
}
