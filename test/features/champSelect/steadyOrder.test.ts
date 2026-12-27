import { test } from 'vitest';
import assert from 'node:assert';
import type { CounterPick } from '../../../src/core/recommendation/generatedTypes.ts';
import { steadyOrder } from '../../../src/features/champSelect/steadyOrder.ts';

const pick = (id: string, score: number): CounterPick => ({ id, score, measured: null, reasons: [] });
const picks = (scores: Record<string, number>) => Object.entries(scores).map(([id, score]) => pick(id, score)).sort((a, b) => b.score - a.score);
const order = (now: Record<string, number>, before?: string[]) =>
  steadyOrder(picks(now), before?.map((id) => pick(id, 0))).map((one) => one.id).join(' ');

test('the first list is in the order of the notes', () => {
  assert.strictEqual(order({ Lux: -0.4, Ahri: 2.1, Zed: 0.3 }), 'Ahri Zed Lux');
});

test('a change that does not show in the numbers moves nobody', () => {
  assert.strictEqual(order({ Lux: 1.4, Ahri: 1.2, Zed: 0.5 }, ['Zed', 'Ahri', 'Lux']), 'Zed Ahri Lux');
  assert.strictEqual(order({ Lux: 0.4, Ahri: 0, Zed: -0.4 }, ['Zed', 'Ahri', 'Lux']), 'Zed Ahri Lux');
});

test('nobody stays above a champion with a higher number', () => {
  assert.strictEqual(order({ Lux: 1.5, Ahri: 1.4, Zed: 0.6 }, ['Zed', 'Ahri', 'Lux']), 'Lux Zed Ahri');
  assert.strictEqual(order({ Lux: -1.4, Ahri: -1.5, Zed: -2.5 }, ['Zed', 'Ahri', 'Lux']), 'Lux Ahri Zed');
});

test('whoever left the list is gone and whoever is new goes in by its note', () => {
  assert.strictEqual(order({ Lux: 0.6, Zed: 0.8, Syndra: 2, Orianna: -1.2 }, ['Lux', 'Ahri', 'Zed']), 'Syndra Lux Zed Orianna');
  // Among those with the same number, before the first it beats.
  assert.strictEqual(order({ Lux: 0.6, Zed: 1.2, Syndra: 0.9 }, ['Lux', 'Zed']), 'Syndra Lux Zed');
});
