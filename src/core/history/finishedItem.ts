// A finished item: what a match is remembered by (a legendary or a pair of boots), not the parts
// and consumables on the way to it.
import type { Db } from '../data/types.ts';

export const isFinishedItem = (db: Db, id: number): boolean =>
  ['legendary', 'boots', 'boots-upgrade'].includes(db.itemById[id]?.category ?? '');
