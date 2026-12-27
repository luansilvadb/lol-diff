// When the Match view draws again and works its build out again.
import { test } from 'vitest';
import assert from 'node:assert';
import type { LivePlayer } from '../../../src/core/live/types.ts';
import { buildKey, viewKey } from '../../../src/features/liveGame/liveKeys.ts';
import { widgetKey } from '../../../src/features/widget/widgetKey.ts';
import { sampleGame } from '../../../src/features/settings/sampleMatch.ts';
import { loadDatabase } from '../../helpers.ts';

const game = sampleGame(loadDatabase())!;

test('the same poll changes nothing, another database changes the view and the build', () => {
  const later = { ...game, gameTime: game.gameTime + 0.5 };
  assert.strictEqual(viewKey(later, true, 1), viewKey(game, true, 1));
  assert.strictEqual(buildKey(later, 1), buildKey(game, 1));
  assert.notStrictEqual(viewKey(game, true, 2), viewKey(game, true, 1));
  assert.notStrictEqual(buildKey(game, 2), buildKey(game, 1));
});

test('a kill or a minion of anybody is drawn, and works no build out again', () => {
  const later = (p: LivePlayer) => ({ ...p, dead: true, respawn: 9, scores: { ...p.scores, deaths: p.scores.deaths + 1, creepScore: p.scores.creepScore + 6 } });
  const fight = { ...game, enemies: game.enemies.map(later), allies: game.allies.map(later) };

  assert.notStrictEqual(viewKey(fight, false, 1), viewKey(game, false, 1));
  assert.strictEqual(buildKey(fight, 1), buildKey(game, 1));
  assert.strictEqual(widgetKey(fight), widgetKey(game));
});
