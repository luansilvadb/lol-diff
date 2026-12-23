// Item build recommendation. Items are scored from their parsed stats against the
// champion's class weights and from what their passives do, adjusted for the enemy laner and
// enemy team threats (damage type, healing, tanks, burst, crowd control, auto-attackers,
// shields; in a match the enemies' real stats and items). The build is then picked item by
// item: each pick is the best next to the items already bought or chosen (synergy.ts).
import type { Champion, Db, Item } from '../../data/types.ts';
import type { TextKey } from '../../shared/json.ts';
import { recommendLoadout } from '../loadout/recommendLoadout.ts';
import { applyEnemyItems, threatWeights } from '../live/enemyItems.ts';
import { enemyDefence } from '../live/enemyProfile.ts';
import { nextPurchase, purchaseOrder } from '../live/purchases.ts';
import type { Build, BuildClass, BuildRequest, ItemStyle, Threats } from '../types.ts';
import { classOf } from './classOf.ts';
import { itemStyle } from './itemStyle.ts';
import { conflicts, lateItem, WEIGHTS } from './itemScoring.ts';
import { scoreItems, type Scored } from './scoreItems.ts';
import { pickBoots, pickStarters } from './starters.ts';
import { synergy, synergyScore } from './synergy.ts';
import { analyzeThreats, threatLines } from './threats.ts';

// Adds items to `chosen` up to `size`: each time the one worth the most next to what is
// already there, never one whose passive is already in the build.
function grow(scored: Scored[], chosen: Item[], size: number, sitWeight: number, cls: ItemStyle): Item[] {
  const out = [...chosen];
  while (out.length < size) {
    let best: Scored | null = null;
    let bestValue = -Infinity;
    for (const s of scored) {
      if (out.includes(s.item) || conflicts(s.item, out)) continue;
      const value = s.base + s.sitScore * sitWeight + synergyScore(s.item, out, cls);
      if (value > bestValue) { best = s; bestValue = value; }
    }
    if (!best) break;
    out.push(best.item);
  }
  return out;
}

// Crit items only for the styles that build crit (no Yun Tal on Garen).
function pickSituational(scored: Scored[], taken: Item[], cls: ItemStyle): Scored[] {
  const situ: Scored[] = [];
  const candidates = scored.filter((x) => x.sitScore > 0 && x.base > 0.6 && ((WEIGHTS[cls].crit || 0) >= 0.5 || !('crit' in x.item.features.stats)));
  for (const s of [...candidates].sort((a, b) => (b.sitScore + b.base * 0.4) - (a.sitScore + a.base * 0.4))) {
    if (situ.length >= 5) break;
    if (!taken.includes(s.item) && !conflicts(s.item, [...taken, ...situ.map((x) => x.item)])) situ.push(s);
  }
  return situ;
}

// The threats of a request: static champion traits, then what the match shows.
function threatsOf(db: Db, req: BuildRequest, laner: Champion | null, weights: Record<string, number>): Threats {
  const enemies = (req.enemyIds || []).map((id) => (id ? db.byId[id] : undefined)).filter((c): c is Champion => !!c);
  const t = applyEnemyItems(db, analyzeThreats(laner, enemies, (e) => weights[e.id] || 1), req.enemyItems || null, weights);
  const allies = Object.values(req.allyItems || {}).flat();
  return { ...t, defence: enemyDefence(db, req), allyGrievous: allies.some((id) => !!db.itemById[id]?.features.flags.grievous) };
}

// Boots follow the item style where it changes what the champion needs: Akali (an assassin who
// builds AP) wants Sorcerer's Shoes, Ezreal (a marksman casting spells) wants haste.
function bootsClass(cls: BuildClass, style: ItemStyle): BuildClass {
  if (style === 'caster-ad') return 'assassin-ad';
  return ['onhit', 'crit-fighter', 'ap-attacker', 'caster-ad'].includes(style) ? cls : style as BuildClass;
}

const ownedLegendaries = (db: Db, ids: number[] | null | undefined) =>
  new Set((ids || []).filter((id) => db.itemById[id] && db.itemById[id].category === 'legendary'));

// Buy order of the core: owned items first, then % penetration and multiplier items last.
const buyOrder = (owned: Set<number>) => (a: Item, b: Item) =>
  (Number(owned.has(b.id)) - Number(owned.has(a.id))) || (lateItem(a) - lateItem(b));

// Why an item: the enemy situation, the player's history, and what it does with the rest.
function reasonsFor(item: Item, scored: Scored | undefined, full: Item[], style: ItemStyle): TextKey[] {
  if (!scored) return [];
  const own = [...scored.sit, ...synergy(item, full.filter((x) => x !== item), style)].filter((r) => r.v > 0).sort((a, b) => b.v - a.v);
  return [...own.map((r) => ({ key: r.key, ...(r.params ? { params: r.params } : {}) })), ...scored.learned];
}

// Only a request that lists the items bought (a running match) says what to buy next.
function addNextPurchase(db: Db, build: Build, req: BuildRequest, reasonsOf: (item: Item) => TextKey[]) {
  if (!req.ownedItems) return;
  build.next = nextPurchase(db, build, req.ownedItems, req.gold ?? null, req.hiddenBoots || null);
  const next = build.next && db.itemById[build.next.id];
  if (build.next && next) build.next.reasons = build.boots && next.id === build.boots.id ? [{ key: build.boots.reason }] : reasonsOf(next);
}

export function recommendBuild(db: Db, req: BuildRequest): Build {
  const champ = db.byId[req.championId];
  if (!champ) throw new Error(`Unknown champion ${req.championId}`);
  const enemyId = req.enemyId || null;
  const role = req.role || champ.positions[0];
  const laner = enemyId ? db.byId[enemyId] || null : null;
  const cls = classOf(champ, role);
  const weights = threatWeights(db, req.enemyStats || null, req.enemyItems || null);
  const t = threatsOf(db, req, laner, weights);
  const owned = ownedLegendaries(db, req.ownedItems);

  // Items follow the champion's own style where its kit differs from the class.
  const style = itemStyle(champ, cls, role);
  const scored = scoreItems(db, champ, style, t, req);
  const byItem = new Map(scored.map((s) => [s.item, s]));
  // Items already bought in game stay in the build (first) and are never replaced. In a
  // running match the situation weighs more, so the core adapts too (not only boots).
  const have = scored.filter((s) => owned.has(s.item.id)).map((s) => s.item);
  const start = grow(scored, have, 3, t.live ? 0.6 : 0.15, style);
  const core = start.slice(0, 3).sort(buyOrder(owned));
  const taken = [...core, ...start.slice(3)];
  const situ = pickSituational(scored, taken, style);
  // In a running match the situation counts more: a fed burst enemy pulls Maw / Edge of Night in.
  // Boots in the slot the game does not report (role quest) leave room for a sixth item.
  const size = req.hiddenBoots ? 6 : 5;
  const full = grow(scored, taken, size, t.live ? 0.6 : 0.3, style).slice(0, size);
  const reasonsOf = (item: Item) => reasonsFor(item, byItem.get(item), full, style);

  const build: Build = {
    championId: champ.id, enemyId, role, cls, style, threats: threatLines(t, weights),
    starters: pickStarters(db, cls, role, laner),
    boots: pickBoots(db, bootsClass(cls, style), t, (WEIGHTS[style].as || 0) >= 0.8),
    core: core.map((item) => ({ id: item.id, stats: byItem.get(item)?.top || [], owned: owned.has(item.id), reasons: reasonsOf(item) })),
    situational: situ.map((s) => ({ id: s.item.id, reasons: reasonsOf(s.item) })),
    full: full.map((i) => i.id),
    order: [],
    ...recommendLoadout(db, { champ, cls, role, laner, threats: t }),
  };
  build.order = purchaseOrder(build);
  addNextPurchase(db, build, req, reasonsOf);
  return build;
}
