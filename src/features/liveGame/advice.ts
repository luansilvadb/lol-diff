// The item the summary suggests and the two other options beside it, each with why it is worth
// buying and how much gold is still missing.
import type { Db } from '../../core/data/types.ts';
import { nextPurchase, planItem } from '../../core/engine/live/purchases.ts';
import type { Build } from '../../core/engine/types.ts';
import type { PlayingGame } from '../../core/live/types.ts';
import type { GameBuild } from './gameModel.ts';
import type { Advice, Option } from './types.ts';

// The stats that have a name to show.
const NAMED = ['ad', 'ap', 'hp', 'armor', 'mr', 'as', 'crit', 'haste', 'lethality', 'armorPen', 'magicPen', 'magicPenFlat', 'lifesteal', 'omnivamp', 'hsp', 'mana', 'manaRegen', 'hpRegen', 'tenacity', 'ms', 'msPct'];

export function reasonsFor(db: Db, build: Build, id: number): Pick<Option, 'reasons' | 'stats'> {
  if (build.next?.id === id && build.next.reasons?.length) return { reasons: build.next.reasons, stats: [] };
  if (build.boots?.id === id) return { reasons: [{ key: build.boots.reason }], stats: [] };
  const entry = [...build.core, ...build.situational].find((e) => e.id === id);
  if (entry?.reasons.length) return { reasons: entry.reasons, stats: [] };
  // Items past the core come without either: what they give says the most.
  const stats = entry?.stats?.length ? entry.stats : Object.keys(db.itemById[id]?.features.stats ?? {}).filter((s) => NAMED.includes(s)).slice(0, 3);
  return { reasons: [], stats };
}

// Any item of the build as an option: the purchase planner prices it against the inventory.
export function optionFor(db: Db, game: PlayingGame, build: Build, id: number): Option {
  const boots = build.boots && id === build.boots.id;
  const alone = boots ? { full: [], boots: build.boots } : { full: [id], boots: null };
  const plan = nextPurchase(db, alone, game.me.items, game.me.gold, game.me.hiddenBoots ?? null);
  const cost = plan ? plan.cost : planItem(db, id, game.me.items).cost;
  const buy = plan?.buy && plan.buy.id !== id ? plan.buy : null;
  return { id, cost, missing: Math.max(0, cost - game.me.gold), buy, ...reasonsFor(db, build, id) };
}

function suggested(db: Db, game: PlayingGame, build: Build): Option | null {
  const next = build.next;
  if (!next || !db.itemById[next.id]) return null;
  const buy = next.buy && next.buy.id !== next.id ? next.buy : null;
  return { id: next.id, cost: next.cost, missing: Math.max(0, next.cost - game.me.gold), buy, ...reasonsFor(db, build, next.id) };
}

export function adviceFor(db: Db, game: PlayingGame, model: GameBuild, starting: boolean): Advice {
  const { build, fullIds } = model;
  const owned = new Set(model.owned);
  const pending = fullIds.filter((id) => !owned.has(id) && db.itemById[id]);
  const option = (id: number) => optionFor(db, game, build, id);
  if (starting) return { state: 'starters', main: null, others: pending.slice(0, 2).map(option) };
  const main = suggested(db, game, build);
  const later = pending.filter((id) => id !== main?.id);
  const fitting = build.situational.map((e) => e.id).filter((id) => db.itemById[id] && !owned.has(id) && !fullIds.includes(id));
  // Done: only the situational items are left to think about.
  const candidates = main ? [later[0], fitting[0], later[1], fitting[1]] : [fitting[0], fitting[1]];
  const ids = [...new Set(candidates.filter((id): id is number => id !== undefined && id !== main?.id))];
  return { state: main ? 'item' : 'done', main, others: ids.slice(0, 2).map(option) };
}

// The card shows the option picked among the others; the suggestion takes its place beside it.
export function focusOn(advice: Advice, id: number | null): { focus: Option | null; others: Option[]; suggested: boolean } {
  const all = advice.main ? [advice.main, ...advice.others] : advice.others;
  const picked = id === null ? undefined : all.find((o) => o.id === id);
  if (!picked || picked === advice.main) return { focus: advice.main, others: advice.others, suggested: true };
  return { focus: picked, others: all.filter((o) => o !== picked).slice(0, 2), suggested: false };
}
