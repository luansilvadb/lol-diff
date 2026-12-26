import { test } from 'vitest';
import assert from 'node:assert';
import type { CounterPick } from '../../../src/core/recommendation/generatedTypes.ts';
import { steadyOrder } from '../../../src/features/champSelect/steadyOrder.ts';

const picks = (scores: Record<string, number>): CounterPick[] =>
  Object.entries(scores).map(([id, score]) => ({ id, score, reasons: [] })).sort((a, b) => b.score - a.score);
const order = (now: Record<string, number>, before?: string[]) =>
  steadyOrder(picks(now), before?.map((id) => ({ id, score: 0, reasons: [] }))).map((pick) => pick.id).join(' ');

test('the first list is in the order of the points', () => {
  assert.strictEqual(order({ Lux: 50, Ahri: 61, Zed: 55 }), 'Ahri Zed Lux');
});

test('a small change of points moves nobody', () => {
  assert.strictEqual(order({ Lux: 57, Ahri: 56, Zed: 55 }, ['Zed', 'Ahri', 'Lux']), 'Zed Ahri Lux');
});

test('nobody stays above a champion that is clearly better', () => {
  assert.strictEqual(order({ Lux: 60, Ahri: 56, Zed: 55 }, ['Zed', 'Ahri', 'Lux']), 'Lux Zed Ahri');
  // Each is close to the next one, but the last is far from the first.
  assert.strictEqual(order({ Lux: 54, Ahri: 52, Zed: 50 }, ['Zed', 'Ahri', 'Lux']), 'Lux Zed Ahri');
});

test('whoever left the list is gone and whoever is new goes in by its points', () => {
  assert.strictEqual(order({ Lux: 50, Zed: 51, Syndra: 58, Orianna: 40 }, ['Lux', 'Ahri', 'Zed']), 'Syndra Lux Zed Orianna');
});
