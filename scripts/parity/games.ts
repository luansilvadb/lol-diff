// Temporary. Matches played from start to end: enemies buy, score and level, the player follows
// what recommendBuild says to buy, and the live functions are asked along the way.
import { nextSkill } from '../../src/core/engine/live/nextSkill.ts';
import { isFinishedBoots, nextPurchase, planItem } from '../../src/core/engine/live/purchases.ts';
import type { Build, BuildRequest } from '../../src/core/engine/types.ts';
import { build } from './builds.ts';
import { history, historySize } from './history.ts';
import { championIds, itemId, role as anyRole, score, team, type Ctx } from './pools.ts';
import type { Recorder } from './record.ts';

interface Match {
  me: string;
  role: string | undefined;
  enemies: string[];
  allies: string[];
  level: number;
  owned: number[];
  enemyItems: Record<string, number[]>;
  allyItems: Record<string, number[]>;
  stats: Record<string, ReturnType<typeof score>>;
  hidden: { id: number | null; finished: boolean } | null | undefined;
}

// Buying an item uses up the parts of its recipe the player already has.
// The depth limit is for the database whose recipes loop.
function buy(ctx: Ctx, owned: number[], id: number, depth = 0) {
  for (const part of depth < 4 ? ctx.db.itemById[id]?.from ?? [] : []) {
    const at = owned.indexOf(part);
    if (at >= 0) owned.splice(at, 1);
    else buy(ctx, owned, part, depth + 1);
  }
  if (!owned.includes(id) && ctx.db.itemById[id]) owned.push(id);
}

function advance(ctx: Ctx, m: Match) {
  const { rng } = ctx;
  m.level = Math.min(18, m.level + rng.between(0, 2));
  for (const id of m.enemies) {
    if (rng.chance(0.55)) (m.enemyItems[id] ??= []).push(itemId(ctx, 0.04));
    const s = (m.stats[id] ??= { kills: 0, deaths: 0, assists: 0 });
    s.kills = (s.kills ?? 0) + (rng.chance(0.3) ? rng.int(3) : 0);
    s.deaths = (s.deaths ?? 0) + (rng.chance(0.3) ? rng.int(2) : 0);
    s.assists = (s.assists ?? 0) + (rng.chance(0.3) ? rng.int(4) : 0);
  }
  for (const id of m.allies) if (rng.chance(0.3)) (m.allyItems[id] ??= []).push(itemId(ctx, 0.04));
}

function request(ctx: Ctx, m: Match, past: unknown): BuildRequest {
  const { rng } = ctx;
  const req: Record<string, unknown> = { championId: m.me };
  if (rng.chance(0.85)) req.enemyId = m.enemies[0];
  req.enemyIds = m.enemies;
  if (m.role !== undefined) req.role = m.role;
  req.enemyItems = structuredClone(m.enemyItems);
  req.enemyStats = structuredClone(m.stats);
  req.enemyLevels = Object.fromEntries(m.enemies.map((id) => [id, Math.max(1, m.level + rng.between(-2, 2))]));
  req.allyItems = structuredClone(m.allyItems);
  req.ownedItems = [...m.owned, ...(rng.chance(0.3) ? [3340] : []), ...(rng.chance(0.05) ? [null, 999999] : [])];
  if (m.hidden !== undefined) req.hiddenBoots = m.hidden;
  if (rng.chance(0.9)) req.gold = rng.chance(0.05) ? null : rng.chance(0.3) ? rng.int(400) : rng.int(5000);
  if (past !== undefined) req.history = past;
  return req as unknown as BuildRequest;
}

function liveCases(ctx: Ctx, rec: Recorder, m: Match, req: BuildRequest, made: Build) {
  const { db, rng } = ctx;
  const owned = req.ownedItems ?? [];
  const gold = req.gold ?? null;
  const hidden = req.hiddenBoots ?? null;
  const args = { full: made.full, boots: made.boots, owned, gold, hidden };
  rec.add('nextPurchase', args, () => nextPurchase(db, made, owned, gold, hidden));
  const target = rng.pick([...made.full, made.boots?.id ?? 1001]);
  rec.add('planItem', { id: target, owned }, () => planItem(db, target, owned));
  const abilities = rng.chance(0.2) ? null : { Q: rng.int(6), W: rng.int(6), E: rng.int(6), R: rng.int(4) };
  rec.add('nextSkill', { skills: made.skills, level: m.level, abilities }, () => nextSkill(made, m.level, abilities));
  const id = owned.length ? rng.pick(owned) : 1001;
  rec.add('isFinishedBoots', { id }, () => isFinishedBoots(db, id));
}

function play(ctx: Ctx, rec: Recorder, me: string) {
  const { db, rng } = ctx;
  const own = db.byId[me].positions;
  const m: Match = {
    me,
    role: rng.chance(0.05) ? undefined : own.length && rng.chance(0.8) ? rng.pick(own) : anyRole(rng),
    enemies: team(ctx, rng.between(3, 5)),
    allies: team(ctx, 4),
    level: 1, owned: [], enemyItems: {}, allyItems: {}, stats: {},
    hidden: rng.chance(0.75) ? undefined : rng.pick([null, { id: null, finished: false }, { id: 1001, finished: false },
      { id: 3013, finished: true }, { id: 3006, finished: false }]),
  };
  const size = rng.chance(0.25) ? historySize(ctx) : 0;
  const past = size ? history(ctx, { me, enemies: m.enemies }, size) : undefined;
  for (let step = 0; step < 24; step++) {
    const req = request(ctx, m, size > 60 && step % 6 ? undefined : past);
    const made = build(ctx, rec, req);
    if (made) {
      liveCases(ctx, rec, m, req, made);
      // Mostly what the app says, sometimes something else.
      const next = made.next?.buy?.id;
      if (next !== undefined && rng.chance(0.75)) buy(ctx, m.owned, next);
      else if (rng.chance(0.2)) m.owned.push(itemId(ctx, 0.2));
    }
    if (m.owned.length > 7) m.owned.splice(rng.int(m.owned.length), 1);
    advance(ctx, m);
  }
}

export function games(ctx: Ctx, rec: Recorder, count: number) {
  const ids = championIds(ctx.db);
  // Every champion gets a match before any gets a second one.
  for (let i = 0; i < count && ids.length; i++) play(ctx, rec, ids[i % ids.length]);
}
