// The whole buy order with what is already bought, each pending item's parts and the gold it
// still takes.
import type { Db } from '../../core/data/types.ts';
import { planItem } from '../../core/engine/live/purchases.ts';
import type { PlayingGame } from '../../core/live/types.ts';
import { optionFor, reasonsFor } from './advice.ts';
import type { GameBuild } from './gameModel.ts';
import type { BuyStep } from './types.ts';

export function buySteps(db: Db, game: PlayingGame, model: GameBuild): BuyStep[] {
  const owned = new Set(model.owned);
  const { build } = model;
  return model.fullIds.filter((id) => db.itemById[id]).map((id): BuyStep => {
    if (owned.has(id)) return { id, state: 'owned', cost: 0, missing: 0, parts: [], ...reasonsFor(db, build, id) };
    const option = optionFor(db, game, build, id);
    // Boots in the slot the game does not report are a part of the boots still to buy.
    const hidden = build.boots?.id === id ? game.me.hiddenBoots?.id : null;
    const plan = planItem(db, id, hidden ? [...game.me.items, hidden] : game.me.items);
    return {
      id, state: build.next?.id === id ? 'next' : 'later', cost: option.cost, missing: option.missing,
      parts: plan.children.map((c) => ({ id: c.id, owned: c.owned })), reasons: option.reasons, stats: option.stats,
    };
  });
}

export const boughtCount = (steps: BuyStep[]) => steps.filter((s) => s.state === 'owned').length;
