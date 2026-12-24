// Temporary. The live functions on inventories and requests no match would follow.
import { nextSkill } from '../../src/core/engine/live/nextSkill.ts';
import { isFinishedBoots, nextPurchase, planItem } from '../../src/core/engine/live/purchases.ts';
import { skillOrder } from '../../src/core/engine/loadout/skills.ts';
import type { Build, BuildClass } from '../../src/core/engine/types.ts';
import { championIds, itemId, itemList, type Ctx } from './pools.ts';
import type { Recorder } from './record.ts';

export const CLASSES: BuildClass[] = ['marksman', 'mage-burst', 'mage-battle', 'mage-artillery', 'assassin-ad', 'bruiser',
  'ap-bruiser', 'tank', 'enchanter', 'support-tank'];

function shop(ctx: Ctx, rec: Recorder) {
  const { db, rng } = ctx;
  const wanted = () => (rng.chance(0.9) ? itemId(ctx, 0) : rng.pick([999999, 0, 1001, 3005]));
  const full = rng.list(rng.int(8), wanted);
  const boots = rng.chance(0.7) ? { id: wanted(), upgrade: rng.chance(0.5) ? null : wanted(), reason: 'build.bootsDefault' } : null;
  // Full inventories and duplicated parts are where the slots count.
  const parts = [...full, ...(boots ? [boots.id] : [])].flatMap((id) => db.itemById[id]?.from ?? []);
  const some = () => (parts.length && rng.chance(0.5) ? rng.pick(parts) : itemId(ctx, 0.15));
  const owned = rng.chance(0.03) ? null : rng.list(rng.int(10), some);
  const gold = rng.chance(0.15) ? null : rng.pick([0, 299, 300, 875, 1300, rng.int(4000), 99999]);
  const hidden = rng.chance(0.6) ? null : rng.pick([{ id: null, finished: false }, { id: 1001, finished: false },
    { id: 3005, finished: true }, { finished: false } as { id: null; finished: boolean }, { id: 2422, finished: false }]);
  const args = { full, boots, owned, gold, hidden };
  const made = { full, boots } as Pick<Build, 'full' | 'boots'>;
  rec.add('nextPurchase', args, () => nextPurchase(db, made, owned, gold, hidden));
  const target = wanted();
  const inventory = rng.chance(0.5) ? owned : itemList(ctx, 8, 0.1);
  rec.add('planItem', { id: target, owned: inventory }, () => planItem(db, target, inventory));
}

export function shopCases(ctx: Ctx, rec: Recorder, count: number) {
  const { db } = ctx;
  for (let i = 0; i < count; i++) shop(ctx, rec);
  for (const id of [...db.items.map((i) => i.id), 0, 3005, 3010, 3013, 3117, 3176, 999999, 2422]) {
    rec.add('isFinishedBoots', { id }, () => isFinishedBoots(db, id));
  }
}

export function skillCases(ctx: Ctx, rec: Recorder, count: number) {
  const { db, rng } = ctx;
  const ids = championIds(db);
  for (let i = 0; i < count && ids.length; i++) {
    const champ = db.byId[ids[i % ids.length]];
    const cls = rng.pick(CLASSES);
    const skills = skillOrder(champ, cls, rng.chance(0.5) ? null : rng.pick(champ.positions.length ? champ.positions : ['TOP']));
    if (rng.chance(0.05)) skills.levels = rng.pick([null, [], ['Q'], ['X', 'Q', 'W']]);
    const level = rng.pick([0, 1, 2, 6, 11, 18, 19, 25, -4, 3.5, rng.between(1, 18)]);
    const points = () => rng.pick([0, 1, 2, 3, 4, 5, 6, null as unknown as number]);
    const abilities = rng.pick([null, {}, { Q: points(), W: points(), E: points(), R: points() }, { Q: points() },
      { Q: 1, W: 1, E: 1, R: 0 }, { Q: 5, W: 5, E: 5, R: 3 }, { X: points(), Y: points() } as Record<string, number>,
      // Fewer points in total than levelled by the order, yet every ability at or above it.
      { Q: 5, W: 5, E: 5, R: 3, X: -2 } as Record<string, number>]) as Record<string, number> | null;
    rec.add('nextSkill', { skills, level, abilities }, () => nextSkill({ skills }, level, abilities));
  }
}
