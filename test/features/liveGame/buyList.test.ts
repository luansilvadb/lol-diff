// The buy order with what is bought and the parts of each item (needs `npm run fetch-data`).
import { test } from 'vitest';
import assert from 'node:assert';
import { boughtCount, buySteps } from '../../../src/features/liveGame/buyList.ts';
import { loadDatabase } from '../../helpers.ts';
import { model } from './model.ts';
import { playing } from './players.ts';

const db = loadDatabase();

test('each step is owned, next or later, and counted once bought', () => {
  const m = model(db, { owned: ['luden'] });
  const steps = buySteps(db, playing({ me: { items: [m.ids.luden] } }), m);
  assert.deepStrictEqual(steps.map((s) => s.state), ['owned', 'later', 'next', 'later']);
  assert.strictEqual(boughtCount(steps), 1);
  assert.deepStrictEqual(steps[0].parts, []);
});

test('a pending item lists its parts, ticking the ones held', () => {
  const m = model(db);
  const rod = db.itemById[m.ids.zhonya].from[0];
  const zhonya = buySteps(db, playing({ me: { items: [rod] } }), m).find((s) => s.id === m.ids.zhonya);
  assert.strictEqual(zhonya?.parts.find((p) => p.id === rod)?.owned, true);
  assert.ok((zhonya?.parts.length ?? 0) > 1);
});

test('boots the game does not list count as a part of the boots to buy', () => {
  const m = model(db);
  const plain = db.itemById[m.ids.boots].from[0];
  const boots = buySteps(db, playing({ me: { hiddenBoots: { id: plain, finished: false } } }), m).find((s) => s.id === m.ids.boots);
  assert.strictEqual(boots?.parts.find((p) => p.id === plain)?.owned, true);
});
