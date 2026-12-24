// Temporary. recommendBuild outside a match: every champion in its roles, in roles that are not
// its own and without one, against nobody and against a wide sample of enemies.
import { ROLES } from '../../src/core/data/types.ts';
import { recommendBuild } from '../../src/core/engine/builds/recommendBuild.ts';
import type { BuildRequest } from '../../src/core/engine/types.ts';
import { history, historySize } from './history.ts';
import { championId, championIds, team, type Ctx } from './pools.ts';
import type { Recorder } from './record.ts';

export const build = (ctx: Ctx, rec: Recorder, req: BuildRequest, loose = false) =>
  rec.add('recommendBuild', req, () => recommendBuild(ctx.db, req), loose);

function request(ctx: Ctx, me: string, role: string | undefined, enemy: string | null): BuildRequest {
  const { rng } = ctx;
  const req: Record<string, unknown> = { championId: me };
  if (enemy !== null || rng.chance(0.3)) req.enemyId = enemy === null && rng.chance(0.5) ? rng.pick(['', 'Nobody']) : enemy;
  const others = team(ctx, rng.between(1, 5));
  if (rng.chance(0.85)) {
    const ids: (string | null)[] = enemy ? [enemy, ...(rng.chance(0.5) ? others.slice(1) : [])] : rng.chance(0.5) ? others : [];
    if (rng.chance(0.1)) ids.push(null, 'Nobody', '');
    req.enemyIds = rng.chance(0.01) ? null : ids;
  }
  if (role !== undefined) req.role = role;
  const size = rng.chance(0.06) ? historySize(ctx) : 0;
  if (size) req.history = history(ctx, { me, enemies: [enemy, ...others] }, size);
  return req as unknown as BuildRequest;
}

// enemies: how many different lane opponents each champion meets in each role.
export function staticBuilds(ctx: Ctx, rec: Recorder, enemies: number, champions = championIds(ctx.db)) {
  const { db, rng } = ctx;
  for (const me of champions) {
    const own = db.byId[me].positions;
    const off = rng.sample(ROLES.filter((r) => !own.includes(r)), 2);
    const roles: (string | undefined)[] = [...own, ...off, undefined];
    for (const role of roles) {
      for (const enemy of [null, ...rng.sample(championIds(db), enemies)]) build(ctx, rec, request(ctx, me, role, enemy));
    }
  }
}

// Unknown champions, empty roles and requests with fields that are null.
export function oddBuilds(ctx: Ctx, rec: Recorder, count: number) {
  const { rng } = ctx;
  const holes = ['enemyId', 'enemyIds', 'role', 'enemyItems', 'enemyStats', 'enemyLevels', 'allyItems', 'ownedItems',
    'hiddenBoots', 'gold', 'history'];
  for (let i = 0; i < count; i++) {
    const me = championId(ctx, 0.15);
    const req: Record<string, unknown> = { championId: me };
    // Written in the order of the request's fields, each null, empty or left out.
    for (const hole of holes) {
      if (!rng.chance(0.3)) continue;
      const byChampion = ['enemyItems', 'enemyStats', 'enemyLevels', 'allyItems'].includes(hole);
      const empty = ['enemyIds', 'ownedItems', 'history'].includes(hole) ? [] : byChampion ? {} : '';
      const zero = hole === 'gold' ? 0 : hole === 'hiddenBoots' ? {} : empty;
      req[hole] = rng.chance(0.5) ? null : zero;
    }
    build(ctx, rec, req as unknown as BuildRequest);
  }
}
