// Confidence is the only visible number in this tab, derived from the two measured parts.
import { test } from 'vitest';
import assert from 'node:assert';
import type { ProgressLane } from '../../../src/core/data/types.ts';
import { confidenceOf } from '../../../src/features/progress/confidence.ts';
import { edgeOf, runeEdgeOf, verdictOf } from '../../../src/features/progress/verdict.ts';
import { MEASURED } from './measured.ts';

test('passes take the stronger part and never show below 98', () => {
  assert.strictEqual(confidenceOf('passes', { wins: 1, margin: 1 }), 98);
  assert.strictEqual(confidenceOf('passes', { wins: 1, margin: 1 }, { wins: 2, margin: 1 }), 99);
});

test('loses take the weaker part and never show above 2', () => {
  assert.strictEqual(confidenceOf('loses', { wins: -1, margin: 1 }), 2);
  assert.strictEqual(confidenceOf('loses', { wins: -1, margin: 1 }, { wins: -2, margin: 1 }), 1);
});

test('ties combine the gains and margins, and clamp to 3 through 97', () => {
  assert.strictEqual(confidenceOf('ties', { wins: 0.5, margin: 1 }, { wins: -0.5, margin: 1 }), 50);
  assert.strictEqual(confidenceOf('ties', { wins: -2, margin: 1 }), 3);
  assert.strictEqual(confidenceOf('ties', { wins: 2, margin: 1 }), 97);
});

test('measured values without rune figures use the item figures alone', () => {
  assert.strictEqual(confidenceOf('ties', { wins: 0.5, margin: 1 }), 84);
});

test('confidence comes from whichever part was measured, in what coach progress writes', () => {
  const found = Object.entries(MEASURED.champions).map(([id, { middle }]) =>
    [id, confidenceOf(verdictOf(middle), edgeOf(middle), runeEdgeOf(middle))]);
  // A tie is the same number whichever of the two carries the same figure.
  assert.deepStrictEqual(Object.fromEntries(found), {
    ItemsPass: 99, ItemsTie: 75, ItemsLose: 1,
    RunesPass: 99, RunesTie: 75, RunesLose: 1,
    Both: 99, Neither: null,
  });
});

test('measured or untried lanes have no confidence number', () => {
  assert.strictEqual(confidenceOf('measuring', { wins: 9, margin: 1 }), null);
  const untried: ProgressLane = { verdict: 'passes', wins: 9, margin: 1, matches: 100, untried: true };
  assert.strictEqual(confidenceOf(verdictOf(untried), { wins: untried.wins!, margin: untried.margin! }), null);
});
