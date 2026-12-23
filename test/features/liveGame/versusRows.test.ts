// The player against one enemy, figure by figure.
import { test } from 'vitest';
import assert from 'node:assert';
import { share, versusRows } from '../../../src/features/liveGame/versusRows.ts';
import { player } from './players.ts';

test('nothing on either side splits the bar in half', () => {
  assert.strictEqual(share(0, 0), 0.5);
  assert.strictEqual(share(3, 1), 0.75);
});

test('every figure comes with the player\'s share of it', () => {
  const me = player('me', { level: 12, itemGold: 6000, scores: { creepScore: 120, wardScore: 9.6 } });
  const other = player('zed', { level: 12, itemGold: 2000, scores: { creepScore: 60, wardScore: 0 } });
  const rows = versusRows(me, other, 600);
  assert.deepStrictEqual(rows.map((r) => r.key), ['cs', 'csm', 'level', 'gold', 'vision']);
  assert.deepStrictEqual(rows.map((r) => [r.mine, r.theirs]), [[120, 60], [12, 6], [12, 12], [6000, 2000], [10, 0]]);
  assert.deepStrictEqual(rows.map((r) => r.share), [2 / 3, 2 / 3, 0.5, 0.75, 1]);
});
