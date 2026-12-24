// When the Match view draws again and works its build out again.
import { test } from 'vitest';
import assert from 'node:assert';
import { buildKey, viewKey } from '../../../src/features/liveGame/liveKeys.ts';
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
