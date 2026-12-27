// What of the engine's answers a screen may draw, as on an old radio.
import { test } from 'vitest';
import assert from 'node:assert';
import type { Progress } from '../../../src/core/recommendation/generatedTypes.ts';
import { foundOf, tuned, type Answer, type Tuned } from '../../../src/features/builds/tuning.ts';
import { kitOf, workedOut } from './stages.ts';

const at = (progress: Progress, n = 1, championId = 'Ahri', role: 'MIDDLE' | 'TOP' = 'MIDDLE'): Answer =>
  ({ kit: kitOf(championId, role, workedOut(n)), items: { progress, failed: false } });
const order = (answer: Answer) => answer.kit?.build.order ?? null;
const items = (n: number) => workedOut(n).items;
const { failed: _, ...none } = foundOf(null);

test('rule 1: what was not worked out yet is not in the answer', () => {
  const reasons = (answer: Answer) => answer.kit?.build.core.flatMap((item) => item.reasons).length;
  const [quick, runes, found, whole] = (['quick', 'runes', 'items', 'whole'] as const).map((step) => tuned(at(step), null));

  assert.strictEqual(quick.kit, null);
  assert.ok(runes.kit?.build.runes && runes.kit.build.skills);
  assert.deepStrictEqual([order(runes), runes.kit.build.starters, runes.kit.build.core, runes.kit.build.next], [[], [], [], null]);
  assert.deepStrictEqual([order(found), reasons(found)], [items(1), 0]);
  assert.deepStrictEqual([order(whole), reasons(whole)], [items(1), 3]);
});

test('rule 1: each part is told as found from its own step on', () => {
  const parts = (step: Progress) => { const { runes, items, reasons } = foundOf(at(step)); return [runes, items, reasons]; };

  assert.deepStrictEqual((['quick', 'runes', 'items', 'whole'] as const).map(parts),
    [[false, false, false], [true, false, false], [true, true, false], [true, true, true]]);
  assert.deepStrictEqual([none.runes, none.items, none.reasons, none.again], [false, false, false, false]);
});

test('rule 2: with the same champion and lane the build on screen stays whole until the new one is ready, then changes at once', () => {
  let screen: Tuned<Answer> = tuned(at('whole', 1), null);
  const seen = (['quick', 'runes', 'items', 'whole'] as const).map((step) => {
    screen = tuned(at(step, 2), screen);
    return [order(screen), screen.kit?.build.runes, foundOf(screen).again];
  });
  const [before, after] = [1, 2].map((n) => kitOf('Ahri', 'MIDDLE', workedOut(n)).build);

  const held = [before.order, before.runes, true];
  assert.deepStrictEqual(seen, [held, held, held, [after.order, after.runes, false]]);
});

test('rule 2: a screen that shows no reasons does not wait for them', () => {
  const screen = tuned(at('items', 2), tuned(at('whole', 1), null), 'items');

  assert.deepStrictEqual([order(screen), screen.again], [items(2), false]);
});

test('rule 2: another champion or another lane keeps nothing of the build before', () => {
  for (const next of [at('quick', 2, 'Lux'), at('quick', 2, 'Ahri', 'TOP')]) {
    const screen = tuned(next, tuned(at('whole', 1), null));
    assert.deepStrictEqual([screen.kit, screen.again], [null, false]);
  }
});

test('rule 3: what could not be worked out is told, without the usual build in its place', () => {
  const lost: Answer[] = [{ ...at('whole'), items: { progress: 'whole', failed: true } }, { ...at('quick'), kit: null, kitError: 'no build' }];
  for (const answer of lost) {
    const screen = tuned(answer, tuned(at('whole', 1), null));
    assert.strictEqual(screen.kit, null);
    assert.deepStrictEqual(foundOf(screen), { ...none, failed: true });
  }
  assert.strictEqual(foundOf(at('whole'), new Error('no engine')).failed, true);
});
