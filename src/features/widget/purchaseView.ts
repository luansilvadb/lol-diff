// What the widget says about the next purchase: the starting items before the first one, then
// the next item with the gold still missing and the part of it already affordable, or nothing
// left to buy. Also how far the gold got and where the purchase sits in the buy order.
import type { PlayingGame } from '../../core/live/types.ts';
import type { GameData } from '../database/index.ts';
import { needsStarters, startersCost, type GameBuild } from '../liveGame/index.ts';

export interface Purchase {
  state: 'starters' | 'item' | 'done';
  // The starting items, or the next item alone; empty when done.
  items: { id: number; count: number }[];
  cost: number;
  missing: number;
  part: { id: number; cost: number } | null;
}

export function purchaseView(data: GameData, game: PlayingGame, { build }: GameBuild): Purchase {
  const gold = game.me.gold;
  if (needsStarters(data, game)) {
    const cost = startersCost(data, build);
    return { state: 'starters', items: build.starters, cost, missing: Math.max(0, cost - gold), part: null };
  }
  const next = build.next;
  if (!next || !data.item(next.id)) return { state: 'done', items: [], cost: 0, missing: 0, part: null };
  const missing = Math.max(0, next.cost - gold);
  // A part is worth naming only while the whole item is still out of reach.
  const part = missing > 0 && next.buy && next.buy.id !== next.id && data.item(next.buy.id) ? next.buy : null;
  return { state: 'item', items: [{ id: next.id, count: 1 }], cost: next.cost, missing, part };
}

// Something can be bought now: the purchase itself or a part of it.
export const readyToBuy = (p: Purchase) => p.state !== 'done' && (p.missing === 0 || !!p.part);

// How much of the purchase the gold held pays for, 0 to 1.
export const goldFraction = (p: Purchase) => (p.cost > 0 ? (p.cost - p.missing) / p.cost : 1);

// The buy order with what is bought and the item being saved for.
export function stripView(model: GameBuild, purchase: Purchase) {
  const owned = new Set(model.owned);
  const saving = purchase.state === 'item' ? purchase.items[0].id : null;
  return model.fullIds.map((id) => ({ id, owned: owned.has(id), next: id === saving && !owned.has(id) }));
}
