// The running match as a moment keeps it. Fields are picked one by one: a snapshot also carries
// names and puuids, which must not reach a file.
import type { LivePlayer, PlayingGame } from '../../live/types.ts';
import type { MomentPlayer, MomentState } from './types.ts';

function playerOf({ championId, position, level, items, scores, dead, keystone, spells }: LivePlayer) {
  return { championId, position, level, items: [...items], scores: { ...scores }, dead, keystone, spells: [...(spells ?? [])] } satisfies MomentPlayer;
}

export function momentState({ gameTime, me, allies, enemies, objectives }: PlayingGame): MomentState {
  const at = allies.findIndex((ally) => ally.name === me.name);
  return {
    t: Math.round(gameTime),
    me: {
      ...playerOf(me),
      // The request takes the player's keystone from the rune page, not from the player list.
      keystone: me.runes?.selectedPerkIds[0] ?? null,
      slot: Math.max(0, at),
      gold: me.gold,
      abilities: { ...me.abilities },
      stats: { ...me.stats },
      hiddenBoots: me.hiddenBoots ?? null,
      runes: [...(me.runes?.selectedPerkIds ?? [])],
    },
    allies: allies.filter((_, i) => i !== at).map(playerOf),
    enemies: enemies.map(playerOf),
    objectives: structuredClone(objectives),
  };
}
