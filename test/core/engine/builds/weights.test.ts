// Stat weights: the table the item scores are built on.
import { test } from 'vitest';
import assert from 'node:assert';
import { WEIGHTS } from '../../../../src/core/engine/builds/weights.ts';

test('every weight is positive: a stat that does not matter is left out', () => {
  for (const [style, weights] of Object.entries(WEIGHTS)) {
    assert.ok(Object.keys(weights).length > 0, style);
    for (const [stat, w] of Object.entries(weights)) assert.ok(w > 0, `${style} ${stat}`);
  }
});

test('only the styles that build crit weigh it enough to count', () => {
  assert.deepStrictEqual(Object.entries(WEIGHTS).filter(([, w]) => w.crit >= 0.5).map(([style]) => style), ['marksman', 'crit-fighter']);
});
