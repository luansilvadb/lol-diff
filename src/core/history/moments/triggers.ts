// When a poll is worth a moment: the player's own items changed (bought, sold, undone), someone
// else finished an item, or nothing was kept for too long. It runs on every poll, so it compares
// two short texts and builds nothing else.
import type { Db } from '../../data/types.ts';
import type { PlayingGame } from '../../live/types.ts';
import { isFinishedItem } from '../finishedItem.ts';
import type { MomentReason } from './types.ts';

export const LONGEST_GAP = 120;

export interface Signature { mine: string; others: string }

const sorted = (items: number[]) => [...items].sort((a, b) => a - b).join(',');

export function signatureOf(db: Db, { me, allies, enemies }: PlayingGame): Signature {
  const finished = (items: number[]) => sorted(items.filter((id) => isFinishedItem(db, id)));
  const others = [...allies.filter((p) => p.name !== me.name), ...enemies];
  return {
    mine: `${sorted(me.items)}|${me.hiddenBoots?.id}|${me.hiddenBoots?.finished}`,
    others: others.map((p) => finished(p.items)).join(';'),
  };
}

// `last`: the signature and game time of the latest moment, null before the first.
export function reasonsFor(next: Signature, t: number, last: (Signature & { t: number }) | null): MomentReason[] {
  if (!last) return ['start'];
  const reasons: MomentReason[] = [];
  if (next.mine !== last.mine) reasons.push('items');
  if (next.others !== last.others) reasons.push('finished');
  if (!reasons.length && t - last.t >= LONGEST_GAP) reasons.push('interval');
  return reasons;
}
