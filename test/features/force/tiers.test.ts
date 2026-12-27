// The rule that puts a champion in a group of the list.
import { test } from 'vitest';
import assert from 'node:assert';
import { TIERS, tierOf } from '../../../src/features/force/tiers.ts';
import { champion } from './example.ts';

const tier = (mean: number, margin: number, values: number[]) => tierOf(champion(mean, margin, values));

test('above the average for certain: at the top only when it is so at all four moments', () => {
  assert.strictEqual(tier(2, 0.5, [3, 1, 2, 2]), 'broken');
  assert.strictEqual(tier(2, 0.5, [5, 3, -1, 1]), 'good');
  assert.strictEqual(tier(2, 0.5, [4, 4, 0, 0]), 'good');
});

test('below the average for certain: at the bottom only when it is so at all four moments', () => {
  assert.strictEqual(tier(-2, 0.5, [-3, -1, -2, -2]), 'worst');
  assert.strictEqual(tier(-2, 0.5, [-5, -3, 1, -1]), 'below');
  assert.strictEqual(tier(-2, 0.5, [-4, -4, 0, 0]), 'below');
});

test('a margin that reaches zero keeps a champion in the middle, whatever its moments', () => {
  for (const values of [[3, 1, 2, 2], [-3, -1, -2, -2], [5, -3, 1, 1]]) {
    for (const [mean, margin] of [[2, 2.01], [2, 2], [-2, 2.01], [-2, 2], [0, 0], [0, 1]]) {
      assert.strictEqual(tier(mean, margin, values), 'average', `${mean} ± ${margin}: ${values}`);
    }
  }
  assert.deepStrictEqual([tier(2, 1.99, [2, 2, 2, 2]), tier(-2, 1.99, [-2, -2, -2, -2])], ['broken', 'worst']);
});

test('the groups go from the best to the worst', () => {
  const means = [3, 3, 0, -3, -3];
  const moments = [[3, 3, 3, 3], [7, 7, -1, -1], [0, 0, 0, 0], [-7, -7, 1, 1], [-3, -3, -3, -3]];
  assert.deepStrictEqual(means.map((mean, i) => tier(mean, 0.5, moments[i])), [...TIERS]);
});
