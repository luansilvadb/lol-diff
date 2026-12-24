// Temporary. Team notes, briefs, ally tips, compositions, rune guide and enemy roles.
import { inferRoles, type RolePick } from '../../src/core/engine/roles.ts';
import { runeGuide, type RuneGuideQuery } from '../../src/core/engine/runes.ts';
import { allyTips, type Pick } from '../../src/core/engine/team/allyTips.ts';
import { championBrief } from '../../src/core/engine/team/briefs.ts';
import { teamComposition } from '../../src/core/engine/team/composition.ts';
import { teamNotes, type TeamQuery } from '../../src/core/engine/team/teamNotes.ts';
import { championId, championIds, role as anyRole, team, type Ctx } from './pools.ts';
import type { Recorder } from './record.ts';

function pick(ctx: Ctx): Pick {
  const { rng } = ctx;
  const out: Pick = {};
  if (rng.chance(0.92)) out.championId = rng.chance(0.08) ? rng.pick([null, '', 'Nobody']) : championId(ctx);
  if (rng.chance(0.7)) out.role = rng.chance(0.15) ? rng.pick([null, '', 'UTILITY']) : anyRole(rng);
  return out;
}

const seats = (ctx: Ctx, max: number): Pick[] => {
  const out = ctx.rng.list(ctx.rng.int(max + 1), () => pick(ctx));
  // The same champion twice, and rarely a seat that is null.
  if (out.length > 1 && ctx.rng.chance(0.06)) out.push({ ...out[0] });
  if (ctx.rng.chance(0.003)) out.push(null as unknown as Pick);
  return out;
};

function teamQuery(ctx: Ctx): TeamQuery {
  const { rng } = ctx;
  const query: TeamQuery = {};
  if (rng.chance(0.95)) query.me = rng.chance(0.003) ? (null as unknown as Pick) : pick(ctx);
  if (rng.chance(0.93)) query.allies = rng.chance(0.003) ? (null as unknown as Pick[]) : seats(ctx, 4);
  if (rng.chance(0.93)) query.enemies = seats(ctx, 5);
  return query;
}

function guideQuery(ctx: Ctx): RuneGuideQuery {
  const { db, rng } = ctx;
  const runes = db.runes.trees.flatMap((t) => t.slots.flat()).map((r) => r.id);
  const keystones = db.runes.trees.flatMap((t) => t.slots[0] ?? []).map((r) => r.id);
  const id = () => (rng.chance(0.7) && keystones.length ? rng.pick(keystones) : rng.pick([...runes, 0, 1, null as unknown as number]));
  const query: Record<string, unknown> = {};
  if (rng.chance(0.8)) query.keystones = rng.list(rng.int(6), id);
  if (rng.chance(0.9)) {
    query.enemies = rng.list(rng.int(6), () => {
      const enemy: Record<string, unknown> = {};
      if (rng.chance(0.95)) enemy.championId = rng.chance(0.08) ? rng.pick([null, '', 'Nobody']) : championId(ctx);
      if (rng.chance(0.6)) enemy.role = rng.chance(0.2) ? rng.pick([null, '']) : anyRole(rng);
      if (rng.chance(0.6)) enemy.keystone = id();
      return rng.chance(0.03) ? null : enemy;
    });
  }
  return query as RuneGuideQuery;
}

function rolePicks(ctx: Ctx): RolePick[] {
  const { rng } = ctx;
  const cells = rng.chance(0.05) ? [-1, 3, 3, 0, 12] : rng.sample([0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 5);
  return rng.list(rng.int(6), () => 0).map((_, i) => ({
    cellId: cells[i % cells.length],
    championId: rng.chance(0.1) ? rng.pick([null, '', 'Nobody']) : championId(ctx),
    role: rng.chance(0.3) ? anyRole(rng) : null,
  }));
}

export function teamCases(ctx: Ctx, rec: Recorder, count: number) {
  const { db } = ctx;
  for (const id of [...championIds(db), 'Nobody']) rec.add('championBrief', { id }, () => championBrief(db.byId[id]));
  for (let i = 0; i < count; i++) {
    const query = teamQuery(ctx);
    rec.add('teamNotes', query, () => teamNotes(db, query));
    const me = pick(ctx);
    const allies = ctx.rng.list(ctx.rng.int(5), () => pick(ctx));
    rec.add('allyTips', { me, allies }, () => allyTips(db, me, allies));
    const ids = team(ctx, ctx.rng.int(6));
    rec.add('teamComposition', { ids }, () => teamComposition(ids.map((id) => db.byId[id])));
    const guide = guideQuery(ctx);
    rec.add('runeGuide', guide, () => runeGuide(db, guide));
    const picks = rolePicks(ctx);
    rec.add('inferRoles', { picks }, () => inferRoles(db, picks));
  }
}
