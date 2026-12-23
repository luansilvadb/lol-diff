// Live players and games with only the fields a test is about.
import type { LivePlayer, PlayingGame } from '../../../src/core/live/types.ts';
import { fixture } from '../../helpers.ts';

export const player = (name: string, over: Record<string, unknown> = {}) => fixture<LivePlayer>({
  championId: name, name, position: null, level: 1, itemGold: 0, items: [], dead: false, ...over,
  scores: { kills: 0, deaths: 0, assists: 0, creepScore: 0, wardScore: 0, ...(over.scores as object) },
});

export const playing = (over: Record<string, unknown> = {}) => fixture<PlayingGame>({
  gameTime: 600, allies: [], enemies: [], feed: [], timeline: [],
  objectives: { ally: { kills: 0 }, enemy: { kills: 0 } }, ...over,
  me: { championId: 'Ahri', gold: 0, items: [], hiddenBoots: undefined, ...(over.me as object) },
});
