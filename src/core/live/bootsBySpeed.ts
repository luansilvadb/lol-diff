// The boots a player wears by how fast they walk, for when nobody saw them being bought: the app was
// opened in the middle of the match, and the game does not list their slot.
import type { Db } from '../data/types.ts';
import type { HiddenBoots, Me } from './types.ts';

const SPEED_SHARD = 5010;
const SHARD_PERCENT = 2.5;
// Over this speed the game gives only part of what is added.
const SOFT_CAP = 415;
const PAST_CAP = 0.8;
const NEAR = 0.5;

// Only a speed that one pair explains to the unit: with any passing bonus there is no answer.
export function bootsBySpeed(me: Me, db: Db, finished: ReadonlySet<number>): HiddenBoots | null {
  const base = me.championId ? db.byId[me.championId]?.stats.movespeed : undefined;
  const speed = me.stats?.moveSpeed;
  if (!base || !speed) return null;
  const percent = me.items.reduce((sum, id) => sum + (db.itemById[id]?.features.stats.msPct ?? 0), 0)
    + (me.runes?.selectedPerkIds.includes(SPEED_SHARD) ? SHARD_PERCENT : 0);
  const fits = (flat: number) => {
    const plain = (base + flat) * (1 + percent / 100);
    return Math.abs((plain > SOFT_CAP ? SOFT_CAP + (plain - SOFT_CAP) * PAST_CAP : plain) - speed) < NEAR;
  };
  const worn = db.items.filter((item) => item.features.stats.ms && fits(item.features.stats.ms));
  if (!worn.length) return null;
  return { id: worn.length === 1 ? worn[0].id : null, finished: worn.some((item) => finished.has(item.id)) };
}
