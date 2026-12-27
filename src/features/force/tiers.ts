// The groups of the list, from the best to the worst, and the rule that puts a champion in one.
import type { ChampionForce } from '../../core/data/types.ts';

export const TIERS = ['broken', 'good', 'average', 'below', 'worst'] as const;
export type Tier = (typeof TIERS)[number];

// The margin comes first: a champion that may as well be on the other side of the average is
// neither strong nor weak, whatever its four moments look like.
export function tierOf({ mean, margin, moments }: Pick<ChampionForce, 'mean' | 'margin' | 'moments'>): Tier {
  if (Math.abs(mean) <= margin) return 'average';
  const always = moments.every(([value]) => Math.sign(value) === Math.sign(mean));
  if (mean > 0) return always ? 'broken' : 'good';
  return always ? 'worst' : 'below';
}
