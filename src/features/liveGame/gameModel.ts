// The running match as the engine reads it, and its answer as the Match view and the widget use
// it.
import type { Role } from '../../core/data/types.ts';
import type { LivePlayer, PlayingGame } from '../../core/live/types.ts';
import type { MatchAnswer, MatchRequest } from '../../core/recommendation/generatedTypes.ts';

// What a running match has to show: the player's role and lane opponent, and the build with all that
// is shown about buying it. Null when the engine has none to give.
export interface OnAir { role: Role | null; opp: LivePlayer | null; data: MatchAnswer | null }

export const isPlaying = (game: { me: unknown } | null | undefined): game is PlayingGame => !!game && !!game.me;

export function matchInput({ gameTime, me, allies, enemies }: PlayingGame): MatchRequest {
  return {
    me: {
      championId: me.championId, name: me.name, position: me.position, items: me.items, level: me.level, gold: me.gold,
      abilities: me.abilities ?? null, hiddenBoots: me.hiddenBoots ?? null, runes: me.runes?.selectedPerkIds ?? [],
      takedowns: me.scores.kills + me.scores.assists,
    },
    allies: allies.map(({ championId, name, position, items }) => ({ championId, name, position, items })),
    enemies: enemies.map(({ championId, position, items }) => ({ championId, position, items })),
    minute: gameTime / 60,
  };
}

export const onAir = (game: PlayingGame, answer: MatchAnswer): OnAir =>
  ({ role: answer.role, opp: answer.opponent === null ? null : game.enemies[answer.opponent] ?? null, data: answer });

// What the Match view shows: a poll that changes none of it leaves the screen as it is. The charts
// redraw less often, so that hovering them is not interrupted every poll. Changes with the database
// (`version`).
export function viewKey(g: PlayingGame, charts: boolean, version: number) {
  return JSON.stringify([version, g.me.items, g.me.hiddenBoots, g.me.level, g.me.gold, g.me.abilities, g.me.runes, g.me.spells,
    [...g.enemies, ...g.allies].map((e) => [e.items, e.level, e.scores, e.dead, e.respawn, e.position, e.rank]),
    g.objectives, (g.timeline || []).length, Math.floor(g.gameTime / (charts ? 20 : 1))]);
}
