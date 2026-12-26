// What changed between two plain values, and back.
import { test } from 'vitest';
import assert from 'node:assert';
import { changedBack, changes } from '../../../../src/core/history/moments/changes.ts';

const before = { minute: 9, gold: 300, me: { champion: 'Ahri', items: [{ id: 1, since: 4 }] }, enemies: [{ level: 8 }, { level: 9 }], leads: [0, 1] };

test('only what changed is told, by its place in a list as long as before', () => {
  const after = { ...before, minute: 10, enemies: [{ level: 8 }, { level: 10 }], leads: [0, 2] };

  assert.deepStrictEqual(changes(before, after), { minute: 10, enemies: { 1: { level: 10 } }, leads: [0, 2] });
  assert.strictEqual(changes(before, { ...before }), undefined);
});

test('the value comes back, with what was added, taken away or made longer', () => {
  const { gold, ...poor } = before;
  const bought = { ...before, me: { ...before.me, items: [{ id: 1, since: 4 }, { id: 2 }] }, previous: { order: [3] } };
  for (const [from, to] of [[before, poor], [poor, before], [before, bought], [bought, before], [before, before], [undefined, before]] as const) {
    const told = changes(from, to);
    assert.deepStrictEqual(changedBack(from, told === undefined ? undefined : JSON.parse(JSON.stringify(told))), to);
  }
  assert.strictEqual(gold, 300);
});
