// The running match as the engine reads it, and its answer as the Match view and the widget use
// it.
import type { Role } from '../../core/data/types.ts';
import type { LivePlayer, PlayingGame } from '../../core/live/types.ts';
import type { Build, MatchAnswer } from '../../core/recommendation/generatedTypes.ts';
import { foundOf, withoutReasons, type Found, type MatchInput } from '../builds/index.ts';

// The build adapted to the live match, with all that is shown about buying it.
export type GameBuild = MatchAnswer;

// What a running match has to show: the player's role and lane opponent, there from the start, and
// the build as far as it was worked out.
export interface OnAir { role: Role | null; opp: LivePlayer | null; data: GameBuild | null; found: Found }

export const NOTHING_YET: OnAir = { role: null, opp: null, data: null, found: foundOf(null) };
export const NO_BUILD: OnAir = { ...NOTHING_YET, found: foundOf(null, true) };

export const isPlaying = (game: { me: unknown } | null | undefined): game is PlayingGame => !!game && !!game.me;

// Who was found to be the opponent, as they are in `game`: whoever was kept is of an earlier poll,
// and dies, buys and farms with nothing asked again.
export const enemyNow = (game: PlayingGame, kept: LivePlayer | null): LivePlayer | null =>
  (kept ? game.enemies.find((enemy) => enemy.name === kept.name) ?? null : null);

// `buildGold` is the gold the build is worked out with: the screens keep a build while the gold
// moves within a bucket, and price the items with the gold held.
export function matchInput({ gameTime, me, allies, enemies, objectives }: PlayingGame, buildGold: number): MatchInput {
  return {
    me: {
      championId: me.championId, name: me.name, position: me.position, items: me.items, level: me.level, gold: me.gold,
      abilities: me.abilities ?? null, hiddenBoots: me.hiddenBoots ?? null, keystone: me.runes?.selectedPerkIds[0] ?? null,
      runes: me.runes?.selectedPerkIds ?? [], spells: me.spells ?? [], dead: me.dead,
      takedowns: me.scores.kills + me.scores.assists,
    },
    allies: allies.map(({ championId, name, position, items, level, keystone, spells }) => ({ championId, name, position, items, level, keystone, spells: spells ?? [] })),
    enemies: enemies.map(({ championId, position, items, level, keystone, spells }) => ({ championId, position, items, level, keystone, spells: spells ?? [] })),
    buildGold,
    // Out of the whole second, which is what a saved moment keeps of the clock.
    minute: Number((Math.round(gameTime) / 60).toFixed(2)),
    towersDown: objectives.ally.towers + objectives.enemy.towers,
  };
}

const unexplained = (data: GameBuild): GameBuild => ({
  ...data, build: withoutReasons(data.build),
  steps: data.steps.map((step) => ({ ...step, reasons: [] })),
  situational: data.situational.map((option) => ({ ...option, reasons: [] })),
});

// Whether `next` recommends what is left of `last`, in the same order. One that has nothing to buy
// only does when all of it was bought: Rust tells no item it did not work out for the match.
function goesOn(next: GameBuild, last: GameBuild): boolean {
  const left = ({ build, owned }: GameBuild) => build.order.filter((id) => !owned.includes(id));
  const [now, before] = [left(next), left(last)];
  if (!now.length) return before.every((id) => next.owned.includes(id));
  let at = 0;
  return now.every((id) => { at = before.indexOf(id, at) + 1; return at > 0; });
}

// What stays on screen while another is worked out goes on being counted with the gold and the level
// of now.
function ofNow(kept: GameBuild, { me }: PlayingGame, answer: MatchAnswer): GameBuild {
  const missing = <T extends { cost: number }>(one: T) => ({ ...one, missing: Math.max(0, one.cost - me.gold) });
  const payable = <T extends { buy: { cost: number } | null }>(one: T): T => (one.buy && one.buy.cost > me.gold ? { ...one, buy: null } : one);
  const { advice: { main, others }, build } = kept;
  const sameSkills = JSON.stringify(build.skills) === JSON.stringify(answer.build.skills);
  return {
    ...kept, build: { ...build, next: build.next && payable(build.next) },
    advice: { ...kept.advice, main: main && missing(payable(main)), others: others.map((one) => missing(payable(one))) },
    steps: kept.steps.map(missing), situational: kept.situational.map((one) => missing(payable(one))),
    nextSkill: sameSkills ? answer.nextSkill : kept.nextSkill,
  };
}

// What goes on screen with an answer of the engine. Before the items are worked out Rust hands back
// the last recommendation with what was bought since taken in, or, without one, what the champion
// usually buys: that is never drawn. A match does not wait for the reasons to change what to buy.
export function onAir(game: PlayingGame, answer: MatchAnswer, last: OnAir | null | undefined): OnAir {
  const found = foundOf(answer);
  const match = { role: answer.role, opp: answer.opponent === null ? null : game.enemies[answer.opponent] ?? null };
  if (found.failed) return { ...NO_BUILD, ...match };
  if (found.items) return { ...match, data: found.reasons ? answer : unexplained(answer), found };
  if (!last?.data) return { ...NOTHING_YET, ...match };
  const data = goesOn(answer, last.data) ? answer : ofNow(last.data, game, answer);
  return { ...match, data, found: { ...last.found, again: true } };
}

// The page recommended for a match is the one worked out before it. Without one Rust names what the
// champion usually brings: that is nobody's answer about this match.
export function wantedRunes(data: GameBuild | null): Build['runes'] {
  const runes = data?.build.runes ?? null;
  return runes?.reasons.includes('loadout.usual') ? null : runes;
}

// What the build depends on besides the player's own items, level and gold: whether they are at the
// shop's reach, the towers, the enemies' items, levels and positions and the allies' items.
export const buildInputs = (game: PlayingGame) => [
  game.me.dead, game.objectives.ally.towers + game.objectives.enemy.towers,
  game.enemies.map((e) => [e.items, e.level, e.position]), game.allies.map((a) => a.items),
];
