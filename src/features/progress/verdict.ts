// What a measured number allows to be said. A verdict is never better than its number: this is the
// last look at it before the player's.
import type { ProgressLane, Verdict } from '../../core/data/types.ts';

// From the best to the least certain, which is also the order of the album.
export const VERDICTS: Verdict[] = ['passes', 'ties', 'loses', 'measuring'];

// A number that may be zero is only a tie when its margin is within this many wins in 100, as
// `coach follow` counts it. With a wider one it may still turn out to be anything.
export const TIE_MARGIN = 3;

export interface Edge { wins: number; margin: number }

export function verdictOfEdge({ wins, margin }: Edge): Verdict {
  if (wins - margin > 0) return 'passes';
  if (wins + margin < 0) return 'loses';
  return margin <= TIE_MARGIN ? 'ties' : 'measuring';
}

export function edgeOf(lane: ProgressLane | null | undefined): Edge | null {
  return typeof lane?.wins === 'number' && typeof lane.margin === 'number' ? { wins: lane.wins, margin: lane.margin } : null;
}

// The more careful of what was found and what the number says. What nobody has tried has no
// answer, whatever the number.
export function verdictOf(lane: ProgressLane | null | undefined): Verdict {
  const edge = edgeOf(lane);
  if (!lane || !edge || lane.untried) return 'measuring';
  return VERDICTS[Math.max(VERDICTS.indexOf(lane.verdict), VERDICTS.indexOf(verdictOfEdge(edge)))];
}

export interface Wait { needed: number; missing: number; share: number }

// How many matches an answer takes: the margin shrinks with the square root of them. Null when more
// matches of the same kind are not what is missing.
export function waitOf(lane: ProgressLane | null): Wait | null {
  const edge = edgeOf(lane);
  if (!lane?.matches || lane.untried || !edge || edge.margin <= TIE_MARGIN) return null;
  const needed = Math.ceil((lane.matches * (edge.margin / TIE_MARGIN) ** 2) / 100) * 100;
  // An estimate, so no closer than to 50.
  const missing = Math.max(50, Math.round((needed - lane.matches) / 50) * 50);
  return { needed, missing, share: lane.matches / needed };
}
