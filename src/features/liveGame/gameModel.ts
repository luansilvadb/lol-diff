// The running match as the engine reads it, and its answer as the Match view and the widget use
// it.
import type { LivePlayer, PlayingGame } from '../../core/live/types.ts';
import type { MatchAnswer } from '../../core/recommendation/generatedTypes.ts';
import type { MatchInput } from '../builds/index.ts';

// The build adapted to the live match, with all that is shown about buying it.
export type GameBuild = MatchAnswer & { opp: LivePlayer | null };

export const isPlaying = (game: { me: unknown } | null | undefined): game is PlayingGame => !!game && !!game.me;

// `buildGold` is the gold the build is worked out with: the screens keep a build while the gold
// moves within a bucket, and price the items with the gold held.
export function matchInput({ me, allies, enemies }: PlayingGame, buildGold: number): MatchInput {
  return {
    me: {
      championId: me.championId, name: me.name, position: me.position, items: me.items, level: me.level, gold: me.gold,
      abilities: me.abilities ?? null, hiddenBoots: me.hiddenBoots ?? null, keystone: me.runes?.selectedPerkIds[0] ?? null,
    },
    allies: allies.map(({ championId, name, items }) => ({ championId, name, items })),
    enemies: enemies.map(({ championId, position, items, level, scores, keystone }) => ({ championId, position, items, level, scores, keystone })),
    buildGold,
  };
}

export const gameBuild = (game: PlayingGame, answer: MatchAnswer): GameBuild =>
  ({ ...answer, opp: answer.opponent === null ? null : game.enemies[answer.opponent] ?? null });

// What the build depends on besides the player's own items, level and gold: the enemies'
// items, levels, scores and positions and the allies' items.
export const buildInputs = (game: PlayingGame) => [game.enemies.map((e) => [e.items, e.level, e.scores, e.position]), game.allies.map((a) => a.items)];
