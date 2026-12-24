// Temporary. The steps behind the answers, compared one by one with their exact numbers, so a
// difference that happens not to change a build still shows.
import { ROLES } from '../../src/core/data/types.ts';
import { classOf } from '../../src/core/engine/builds/classOf.ts';
import { itemStyle } from '../../src/core/engine/builds/itemStyle.ts';
import { scoreItems } from '../../src/core/engine/builds/scoreItems.ts';
import { situational } from '../../src/core/engine/builds/situational.ts';
import { synergy } from '../../src/core/engine/builds/synergy.ts';
import { WEIGHTS } from '../../src/core/engine/builds/weights.ts';
import { blindScore, matchup } from '../../src/core/engine/counters/matchup.ts';
import { championRecord, counterNudge, itemLessons } from '../../src/core/engine/history/learning.ts';
import { tune } from '../../src/core/engine/loadout/presets.ts';
import { typicalKeystone } from '../../src/core/engine/loadout/runePages.ts';
import { skillOrder } from '../../src/core/engine/loadout/skills.ts';
import type { BuildRequest, ItemStyle } from '../../src/core/engine/types.ts';
import { history, historySize } from './history.ts';
import { championId, championIds, itemId, role as anyRole, team, type Ctx } from './pools.ts';
import type { Recorder } from './record.ts';
import { CLASSES } from './live.ts';
import { threats } from './threats.ts';

const STYLES = Object.keys(WEIGHTS) as ItemStyle[];

function championSteps(ctx: Ctx, rec: Recorder) {
  const { db, rng } = ctx;
  for (const id of championIds(db)) {
    const c = db.byId[id];
    for (const role of [...ROLES, null, '']) {
      rec.add('classOf', { id, role }, () => classOf(c, role as string | null));
      const cls = rng.chance(0.6) ? classOf(c, role as string | null) : rng.pick(CLASSES);
      rec.add('itemStyle', { id, cls, role }, () => itemStyle(c, cls, role as string | null));
      rec.add('skillOrder', { id, cls, role }, () => skillOrder(c, cls, role as string | null));
      rec.add('typicalKeystone', { cls, role, champ: id }, () => typicalKeystone(db, cls, role as string | null, c));
    }
    const own = rng.chance(0.5) ? undefined : { [rng.pick(championIds(db))]: team(ctx, 3), [id]: team(ctx, rng.int(9)) };
    rec.add('blindScore', { me: id, overrides: own }, () => blindScore(c, own ?? {}));
  }
}

function itemSteps(ctx: Ctx, rec: Recorder) {
  const { db, rng } = ctx;
  if (!db.items.length) return;
  const legendary = db.items.filter((i) => i.category === 'legendary');
  const any = () => (legendary.length && rng.chance(0.8) ? rng.pick(legendary) : rng.pick(db.items));
  const item = any();
  const chosen = rng.list(rng.int(6), any);
  const style = rng.pick(STYLES);
  const t = threats(ctx);
  rec.add('synergy', { item: item.id, chosen: chosen.map((i) => i.id), style },
    () => synergy(db.itemById[item.id], chosen.map((i) => db.itemById[i.id]), style));
  rec.add('situational', { item: item.id, style, threats: t }, () => situational(db.itemById[item.id], style, t));
}

function scoring(ctx: Ctx, rec: Recorder) {
  const { db, rng } = ctx;
  const id = championId(ctx, 0);
  const style = rng.pick(STYLES);
  const t = threats(ctx);
  const enemies = team(ctx, rng.int(6));
  const req: Record<string, unknown> = { championId: id };
  if (rng.chance(0.7)) req.enemyId = rng.chance(0.2) ? rng.pick([null, '']) : enemies[0] ?? null;
  if (rng.chance(0.8)) req.enemyIds = [...enemies, ...(rng.chance(0.2) ? [null] : [])];
  const size = historySize(ctx);
  if (size) req.history = history(ctx, { me: id, enemies }, size);
  const run = () => scoreItems(db, db.byId[id], style, t, req as unknown as BuildRequest).map(({ item, ...rest }) => ({ id: item.id, ...rest }));
  rec.add('scoreItems', { style, threats: t, req }, run);
}

function historySteps(ctx: Ctx, rec: Recorder) {
  const { rng } = ctx;
  const me = championId(ctx, 0);
  const enemies = team(ctx, rng.int(6));
  const games = rng.chance(0.05) ? null : history(ctx, { me, enemies }, historySize(ctx));
  const enemyId = rng.chance(0.3) ? rng.pick([null, '']) : enemies[0] ?? championId(ctx);
  const enemyIds = [...enemies, ...(rng.chance(0.2) ? [null] : []), ...(rng.chance(0.1) ? [itemId(ctx, 0) as unknown as string] : [])]
    .filter((e) => e === null || typeof e === 'string');
  const args = { history: games, championId: me, enemyId, enemyIds };
  rec.add('itemLessons', args, () => itemLessons(games, { championId: me, enemyId, enemyIds }));
  const short = { history: games, championId: me, enemyId };
  rec.add('championRecord', short, () => championRecord(games, me, enemyId));
  rec.add('counterNudge', short, () => counterNudge(games, me, enemyId));
}

function pairSteps(ctx: Ctx, rec: Recorder) {
  const { db, rng } = ctx;
  const me = championId(ctx, 0);
  const enemy = championId(ctx, 0);
  const role = rng.chance(0.15) ? rng.pick([null, '']) : anyRole(rng);
  const own = rng.chance(0.6) ? undefined : { [enemy]: [...team(ctx, rng.int(4)), me], [me]: rng.chance(0.5) ? [enemy] : [] };
  rec.add('matchup', { me, enemy, role, overrides: own }, () => matchup(db.byId[me], db.byId[enemy], role as string | null, own ?? {}));
  const laner = rng.chance(0.2) ? null : championId(ctx, 0);
  const cls = rng.pick(CLASSES);
  const t = threats(ctx);
  const champ = rng.chance(0.9) ? me : null;
  rec.add('tune', { cls, role, laner, threats: t, champ },
    () => tune(cls, role as string | null, laner ? db.byId[laner] : null, t, champ ? db.byId[champ] : null));
}

export function internalCases(ctx: Ctx, rec: Recorder, count: number) {
  championSteps(ctx, rec);
  if (!ctx.db.champions.length) return;
  for (let i = 0; i < count; i++) {
    itemSteps(ctx, rec);
    pairSteps(ctx, rec);
    if (i % 3 === 0) historySteps(ctx, rec);
    if (i % 5 === 0) scoring(ctx, rec);
  }
}
