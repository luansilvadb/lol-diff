// The running match as the engine reads it, and its answer as the screens use it.
import { test } from 'vitest';
import assert from 'node:assert';
import type { PlayingGame } from '../../../src/core/live/types.ts';
import type { MatchAnswer } from '../../../src/core/recommendation/generatedTypes.ts';
import { matchInput, onAir, viewKey } from '../../../src/features/liveGame/gameModel.ts';
import { fixture } from '../../helpers.ts';
import { player, playing } from './players.ts';

const game = playing({ me: { scores: { kills: 3, assists: 4 } }, enemies: [player('Zed'), player('Vi')] });

test('the engine is asked with the minutes played and the takedowns', () => {
  const { minute, me } = matchInput(game);

  assert.deepStrictEqual([minute, me.takedowns], [10, 7]);
});

test('the lane opponent is the enemy at the place the engine says, when it knows one', () => {
  const opponent = (place: number | null) => onAir(game, fixture<MatchAnswer>({ role: 'MIDDLE', opponent: place })).opp?.name ?? null;

  assert.deepStrictEqual([opponent(1), opponent(null), opponent(5)], ['Vi', null, null]);
});

test('the key changes with what is seen and with the database, and holds longer under the charts', () => {
  const later = (change: Partial<PlayingGame>, charts = false, version = 1) => viewKey({ ...game, ...change }, charts, version) !== viewKey(game, charts, 1);

  assert.deepStrictEqual([later({ gameTime: 600.9 }), later({ gameTime: 603 }), later({ gameTime: 603 }, true)], [false, true, false]);
  assert.deepStrictEqual([later({ enemies: [player('Zed', { dead: true }), player('Vi')] }, true), later({}, false, 2)], [true, true]);
});
