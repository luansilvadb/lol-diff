// The player against one enemy, figure by figure, with each side's share for the split bars.
import type { LivePlayer } from '../../core/live/types.ts';
import { csPerMinute } from './format.ts';

export type VersusKey = 'cs' | 'csm' | 'level' | 'gold' | 'vision';

export interface VersusFigure { key: VersusKey; mine: number; theirs: number; share: number }

// Nothing on either side splits the bar in half instead of dividing by zero.
export const share = (a: number, b: number) => (a + b > 0 ? a / (a + b) : 0.5);

export function versusRows(me: LivePlayer, other: LivePlayer, gameTime: number): VersusFigure[] {
  const row = (key: VersusKey, f: (p: LivePlayer) => number): VersusFigure => ({ key, mine: f(me), theirs: f(other), share: share(f(me), f(other)) });
  return [
    row('cs', (p) => p.scores.creepScore),
    row('csm', (p) => csPerMinute(p.scores.creepScore, gameTime)),
    row('level', (p) => p.level),
    row('gold', (p) => p.itemGold),
    row('vision', (p) => Math.round(p.scores.wardScore)),
  ];
}
