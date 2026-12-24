// Temporary. suggestCounters, championMatchups and closestPage.
import { ROLES } from '../../src/core/data/types.ts';
import { championMatchups, suggestCounters, type CounterRequest } from '../../src/core/engine/counters/suggestCounters.ts';
import { closestPage } from '../../src/core/engine/loadout/runePages.ts';
import type { RunePage } from '../../src/core/engine/types.ts';
import { history, historySize } from './history.ts';
import { championId, championIds, role as anyRole, team, type Ctx } from './pools.ts';
import type { Recorder } from './record.ts';

const counters = (ctx: Ctx, rec: Recorder, req: CounterRequest, loose = false) =>
  rec.add('suggestCounters', req, () => suggestCounters(ctx.db, req), loose);

function overrides(ctx: Ctx) {
  const { rng } = ctx;
  const list = () => [...team(ctx, rng.int(5)), ...(rng.chance(0.1) ? [null, 'Nobody'] : [])] as string[];
  const keys = [...team(ctx, rng.int(5)), ...(rng.chance(0.15) ? ['Nobody', '12'] : [])];
  return Object.fromEntries(keys.map((id) => [id, rng.chance(0.02) ? (null as unknown as string[]) : list()]));
}

function richRequest(ctx: Ctx): CounterRequest {
  const { db, rng } = ctx;
  const req: Record<string, unknown> = { role: rng.chance(0.1) ? rng.pick([null, '']) : anyRole(rng) };
  const enemy = rng.chance(0.75) ? championId(ctx) : rng.pick([null, '']);
  if (rng.chance(0.95)) req.enemyId = enemy;
  const enemies = [...(enemy ? [enemy] : []), ...team(ctx, rng.int(5))];
  const orNull = <T>(value: T) => (rng.chance(0.004) ? null : value);
  if (rng.chance(0.8)) req.allyIds = orNull([...team(ctx, rng.int(5)), ...(rng.chance(0.05) ? ['Nobody'] : [])]);
  if (rng.chance(0.8)) req.enemyIds = orNull(enemies);
  if (rng.chance(0.5)) req.excludeIds = orNull(team(ctx, rng.int(12)));
  const keys = () => rng.sample(db.champions.map((c) => c.key), rng.int(Math.max(1, db.champions.length)));
  if (rng.chance(0.3)) req.pickableIds = rng.chance(0.2) ? rng.pick([null, []]) : keys();
  if (rng.chance(0.4)) req.pool = rng.chance(0.1) ? null : Object.fromEntries(rng.sample(ROLES, rng.int(6)).map((r) => [r, team(ctx, rng.int(20))]));
  const points = () => rng.pick([0, 500, 19999, 20000, 35000, 100000, 250000, 1234567, 90000000, rng.int(400000)]);
  if (rng.chance(0.4)) req.mastery = rng.chance(0.1) ? null : Object.fromEntries(keys().map((key) => [key, points()]));
  if (rng.chance(0.4)) req.overrides = rng.chance(0.01) ? null : overrides(ctx);
  const size = rng.chance(0.4) ? historySize(ctx) : 0;
  if (size) req.history = history(ctx, { me: championId(ctx, 0), enemies }, size, rng.chance(0.2));
  if (rng.chance(0.3)) req.limit = rng.pick([null, 0, 1, 3, 15, 50, 1000, -3, 2.7]);
  return req as unknown as CounterRequest;
}

export function counterCases(ctx: Ctx, rec: Recorder, rich: number, everyEnemy: boolean) {
  const { rng } = ctx;
  const enemies = everyEnemy ? [null, ...championIds(ctx.db)] : [null, ...team(ctx, 6)];
  for (const role of [...ROLES, null]) for (const enemyId of enemies) counters(ctx, rec, { role, enemyId });
  for (let i = 0; i < rich; i++) {
    const req = richRequest(ctx);
    counters(ctx, rec, req, !!req.history?.some((g) => g && 'date' in g));
  }
  for (const id of [...championIds(ctx.db), 'Nobody']) {
    rec.add('championMatchups', { id }, () => championMatchups(ctx.db, id));
    if (rng.chance(0.6)) {
      const own = overrides(ctx);
      if (rng.chance(0.3)) own[id] = team(ctx, rng.int(12));
      rec.add('championMatchups', { id, overrides: own }, () => championMatchups(ctx.db, id, own));
    }
  }
}

function page(ctx: Ctx): RunePage {
  const { rng } = ctx;
  const id = () => rng.pick([8000, 8005, 8008, 8100, 8112, 8200, 5008, 5011, rng.int(9000)]);
  return { primaryStyleId: rng.pick([8000, 8100, 8200]), subStyleId: rng.pick([8000, 8100, 8300]), selectedPerkIds: rng.list(rng.pick([0, 1, 6, 9]), id) };
}

export function pageCases(ctx: Ctx, rec: Recorder, count: number) {
  const { rng } = ctx;
  for (let i = 0; i < count; i++) {
    const ours = page(ctx);
    const pages = rng.list(rng.int(5), () => {
      const p: Record<string, unknown> = {};
      const other: RunePage = rng.chance(0.4) ? ours : page(ctx);
      if (rng.chance(0.95)) p.primaryStyleId = rng.chance(0.03) ? null : other.primaryStyleId;
      if (rng.chance(0.95)) p.subStyleId = other.subStyleId;
      p.selectedPerkIds = [...other.selectedPerkIds, ...(rng.chance(0.05) ? [null] : [])];
      if (rng.chance(0.9)) p.spells = [4, rng.int(30)];
      return p as unknown as RunePage;
    });
    rec.add('closestPage', { pages, ours }, () => closestPage(pages, ours));
  }
}
