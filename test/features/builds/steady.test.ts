// What stays on screen while another question about the same champion is worked out.
import { test } from 'vitest';
import assert from 'node:assert';
import type { Kit, Progress } from '../../../src/core/recommendation/generatedTypes.ts';
import { steady } from '../../../src/features/builds/steady.ts';
import { fixture } from '../../helpers.ts';

const kit = (order: number[], role = 'MIDDLE', championId = 'Ahri') =>
  fixture<Kit>({ build: { championId, role, order, core: order.map((id) => ({ id })), runes: `of ${order}` } });
const next = (progress: Progress, of = kit([1, 2])) => ({ kit: of, items: { progress } });
const order = (answer: { kit: Kit | null }) => answer.kit?.build.order;

test('the items on screen stay until the new ones are worked out; the rest of the build is the new one', () => {
  const kept = steady(next('quick'), kit([3, 4]));

  assert.deepStrictEqual([order(kept), kept.kit.build.core.map((e) => e.id)], [[3, 4], [3, 4]]);
  assert.strictEqual(kept.kit.build.runes as unknown, 'of 1,2');
  assert.deepStrictEqual(order(steady(next('items'), kit([3, 4]))), [1, 2]);
});

test('while only the runes are worked out the items still stay', () => {
  assert.deepStrictEqual(order(steady(next('runes'), kit([3, 4]))), [3, 4]);
});

test('another champion, another lane and a build without items keep nothing', () => {
  for (const last of [kit([3], 'TOP'), kit([3], 'MIDDLE', 'Lux'), kit([]), null, undefined])
    assert.deepStrictEqual(order(steady(next('quick'), last)), [1, 2]);
});
