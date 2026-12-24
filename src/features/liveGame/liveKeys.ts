// What the Match view depends on: the shown snapshot changes with `viewKey`, the build is worked
// out again only when `buildKey` does. Both change with the database (`version`).
import type { PlayingGame } from '../../core/live/types.ts';
import { buildInputs } from './gameModel.ts';

export function viewKey(g: PlayingGame, charts: boolean, version: number) {
  return JSON.stringify([version, g.me.items, g.me.level, g.me.gold, g.me.abilities, g.me.runes, g.me.spells, [...g.enemies, ...g.allies].map((e) => [e.items, e.level, e.scores, e.dead, e.respawn, e.position, e.rank]),
    // The charts redraw less often, so hovering them is not interrupted every poll.
    g.objectives, (g.timeline || []).length, Math.floor(g.gameTime / (charts ? 20 : 1))]);
}

export const buildKey = (g: PlayingGame, version: number) =>
  JSON.stringify([version, g.me.items, g.me.hiddenBoots, g.me.level, Math.floor(g.me.gold / 100), g.me.runes?.selectedPerkIds[0], buildInputs(g)]);
