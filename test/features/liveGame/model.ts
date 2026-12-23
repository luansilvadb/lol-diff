// A small build over the bundled database: four items in order, one more that fits the match.
import type { Db } from '../../../src/core/data/types.ts';
import type { GameBuild } from '../../../src/features/liveGame/gameModel.ts';
import { fixture } from '../../helpers.ts';

const NAMES = { luden: "Luden's Echo", boots: "Sorcerer's Shoes", zhonya: "Zhonya's Hourglass", void: 'Void Staff', heart: 'Frozen Heart' };
type Name = keyof typeof NAMES;

export function model(db: Db, { owned = [] as Name[], next = 'zhonya' as Name | null } = {}) {
  const ids = Object.fromEntries(Object.entries(NAMES).map(([k, n]) => [k, db.items.find((i) => i.nameEn === n)!.id])) as Record<Name, number>;
  const order = [ids.luden, ids.boots, ids.zhonya, ids.void];
  const item = (id: number, key?: string) => ({ id, reasons: key ? [{ key }] : [], stats: [] });
  const build = {
    order,
    boots: { id: ids.boots, upgrade: null, reason: 'build.bootsSorcerer' },
    core: [item(ids.luden, 'build.synAp'), item(ids.zhonya, 'build.stasis')],
    situational: [item(ids.heart, 'build.armor')],
    next: next && { id: ids[next], cost: db.itemById[ids[next]].gold.total },
  };
  return { ...fixture<GameBuild>({ build, fullIds: order, owned: owned.map((k) => ids[k]) }), ids };
}
