// The option picked among the others takes the card's place; what is suggested and why is the
// engine's (tested in Rust).
import { test } from 'vitest';
import assert from 'node:assert';
import { focusOn } from '../../../src/features/liveGame/advice.ts';
import type { Advice } from '../../../src/core/recommendation/generatedTypes.ts';

const option = (id: number) => ({ id, cost: 0, missing: 0, buy: null, reasons: [], stats: [] });
const advice: Advice = { state: 'item', main: option(1), others: [option(2), option(3)] };

test('picking another option puts the suggestion beside it, and picking it again returns', () => {
  const picked = focusOn(advice, 2);
  assert.strictEqual(picked.suggested, false);
  assert.strictEqual(picked.focus?.id, 2);
  assert.deepStrictEqual(picked.others.map((o) => o.id), [1, 3]);
  assert.strictEqual(focusOn(advice, 1).suggested, true);
  assert.strictEqual(focusOn(advice, 999999).focus?.id, 1);
});
