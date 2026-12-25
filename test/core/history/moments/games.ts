// Games and answers for the tests of the moments, out of the invented match of the simulation
// (needs `npm run fetch-data`).
import * as demo from '../../../../src/core/demo/index.ts';
import type { GameMode } from '../../../../src/core/lcu/types.ts';
import { normalize } from '../../../../src/core/live/normalize.ts';
import type { LivePlayer, PlayingGame } from '../../../../src/core/live/types.ts';
import type { ItemQuestion, ItemSeat, MatchAnswer } from '../../../../src/core/recommendation/generatedTypes.ts';
import { fixture, loadDatabase } from '../../../helpers.ts';

export const db = loadDatabase();
export const item = (name: string) => db.items.find((i) => i.nameEn === name)!.id;
export const ranked = fixture<GameMode>({ key: 'rankedSolo', queueId: 420, recorded: true });

export const gameAt = (t: number) => normalize(demo.snapshot(db, t), db, demo.roster()) as PlayingGame;

// The game at `t` with the player holding `items`, and nothing else of anyone changing over time.
export function held(t: number, items: number[], base = gameAt(600)): PlayingGame {
  return { ...base, gameTime: t, me: { ...base.me, items }, allies: base.allies.map((a) => (a.name === base.me.name ? { ...a, items } : a)) };
}

export const withEnemy = (game: PlayingGame, items: number[]): PlayingGame =>
  ({ ...game, enemies: game.enemies.map((e, i) => (i === 0 ? { ...e, items } : e)) });

// What the engine worked the items of `game` out from, as large as it gets.
export function questionOf({ gameTime, me, allies, enemies }: Pick<PlayingGame, 'gameTime' | 'me' | 'allies' | 'enemies'>, order: number[] = []): ItemQuestion {
  const seat = (p: Pick<LivePlayer, 'championId' | 'position' | 'level' | 'items' | 'keystone'>): ItemSeat => ({
    champion: p.championId ?? undefined, role: p.position ?? undefined, level: p.level, keystone: p.keystone ?? undefined,
    items: p.items.map((id) => ({ id, since: gameTime / 60 })),
  });
  return {
    minute: gameTime / 60, gold: me.gold, me: seat(me), allies: allies.filter((a) => a.name !== me.name).map(seat), enemies: enemies.map(seat),
    previous: { order, minute: gameTime / 60, earned: 9000, owned: me.items, towersDown: 2, goldLead: 0, leads: [0, 0, 0, 0, 0], enemyItems: 0 },
  };
}

export function answer(order: number[], main: number, missing = 100, question?: ItemQuestion): MatchAnswer {
  return fixture<MatchAnswer>({
    items: { progress: 'whole', question },
    role: 'MIDDLE', opponent: 2, fullIds: order, starting: false,
    build: { boots: { id: 3020, upgrade: null, reasons: [{ key: 'boots' }] }, next: { id: main, cost: 3000, buy: null } },
    advice: { state: 'item', main: { id: main, cost: 3000, missing, buy: null }, others: [] },
  });
}

// Every name and puuid the simulated match knows, which no file may hold.
export const identities = () => {
  const game = gameAt(600);
  return [...game.allies, ...game.enemies].flatMap((p) => [p.name, p.name.split('#')[0], p.puuid].filter((x): x is string => !!x))
    .filter((x) => x !== 'You' && x.length > 3);
};
