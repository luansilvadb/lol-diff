// Temporary. The threat steps of a build, and threat profiles made up for the item rules.
import { analyzeThreats, threatLines } from '../../src/core/engine/builds/threats.ts';
import { applyEnemyItems, threatWeights } from '../../src/core/engine/live/enemyItems.ts';
import { enemyDefence, enemyEffects } from '../../src/core/engine/live/enemyProfile.ts';
import type { BuildRequest, Threats } from '../../src/core/engine/types.ts';
import { championId, itemsByChampion, levels, scoreLine, team, type Ctx } from './pools.ts';
import type { Recorder } from './record.ts';

// A profile with round values often, so the thresholds are hit exactly.
export function threats(ctx: Ctx): Threats {
  const { rng } = ctx;
  const share = () => (rng.chance(0.5) ? rng.pick([0, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5, 0.6, 0.8, 1]) : rng.next());
  const t: Threats = {
    ad: share(), ap: share(), healing: share(), tanks: share(), burstAD: share() / 2, burstAP: share() / 2,
    cc: rng.pick([0, 1.6, 2, 2.2, rng.next() * 3]), autoAttack: share(), shields: share(), empty: rng.chance(0.05),
  };
  if (rng.chance(0.4)) t.antiHeal = share();
  if (rng.chance(0.3)) t.pen = { armor: share(), magic: share() };
  if (rng.chance(0.3)) t.live = true;
  if (rng.chance(0.4)) t.defence = { armor: rng.between(20, 260), mr: rng.between(20, 180), hp: rng.between(500, 5500) };
  if (rng.chance(0.5)) t.allyGrievous = rng.chance(0.3);
  return t;
}

export function threatCases(ctx: Ctx, rec: Recorder, count: number) {
  const { db, rng } = ctx;
  if (!db.champions.length) return;
  for (let i = 0; i < count; i++) {
    const ids = team(ctx, rng.int(6));
    const weight = () => rng.pick([0.4, 1, 1.8, 3, Math.round(rng.next() * 300) / 100, 0]);
    const weights = Object.fromEntries(ids.filter(() => rng.chance(0.6)).map((id) => [id, weight()]));
    const laner = rng.chance(0.3) ? null : ids[0] ?? championId(ctx, 0);
    const list = ids.map((id) => db.byId[id]);
    const analyzed = rec.add('analyzeThreats', { laner, enemies: ids, weights },
      () => analyzeThreats(laner ? db.byId[laner] : null, list, (e) => weights[e.id] || 1));
    // A NaN share (a base with holes) would not survive JSON as an argument.
    const sound = analyzed && Object.values(analyzed).every((v) => !Number.isNaN(v));
    const made = rng.chance(0.5) && sound ? analyzed : threats(ctx);
    rec.add('threatLines', { threats: made, weights }, () => threatLines(made, weights));
    const enemyItems = rng.chance(0.05) ? null : itemsByChampion(ctx, ids, 6, 0.01);
    // Only the fields analyzeThreats gives: the engine never adjusts a profile twice.
    const { antiHeal, pen, live, defence, allyGrievous, ...bare } = made;
    rec.add('applyEnemyItems', { threats: bare, enemyItems, weights }, () => applyEnemyItems(db, bare, enemyItems, weights));
    rec.add('enemyEffects', { enemyItems, weights }, () => enemyEffects(db, enemyItems, weights));
    const enemyStats = rng.chance(0.05) ? null : scoreLine(ctx, ids);
    rec.add('threatWeights', { enemyStats, enemyItems }, () => threatWeights(db, enemyStats, enemyItems));
    const req: BuildRequest = { championId: 'x' };
    if (rng.chance(0.8)) req.enemyId = laner;
    if (rng.chance(0.85)) req.enemyItems = enemyItems;
    if (rng.chance(0.9)) req.enemyLevels = levels(ctx, [...ids, ...(rng.chance(0.1) ? ['Nobody'] : [])]);
    rec.add('enemyDefence', req, () => enemyDefence(db, req));
  }
}
