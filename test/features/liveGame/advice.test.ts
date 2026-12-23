// What the summary suggests and the two options beside it (needs `npm run fetch-data`).
import { test } from 'vitest';
import assert from 'node:assert';
import { adviceFor, focusOn, optionFor, reasonsFor } from '../../../src/features/liveGame/advice.ts';
import { loadDatabase } from '../../helpers.ts';
import { model } from './model.ts';
import { playing } from './players.ts';

const db = loadDatabase();
const m = model(db);

test('an option is priced against the inventory and offers the biggest part affordable', () => {
  const option = optionFor(db, playing({ me: { gold: 1300 } }), m.build, m.ids.zhonya);
  assert.strictEqual(option.missing, option.cost - 1300);
  assert.ok(option.buy && option.buy.cost <= 1300);
  assert.deepStrictEqual(option.reasons, [{ key: 'build.stasis' }]);
});

test('an item without a reason is told by what it gives', () => {
  const { reasons, stats } = reasonsFor(db, m.build, m.ids.void);
  assert.deepStrictEqual(reasons, []);
  assert.ok(stats.includes('ap'));
});

test('before the first item the options are what comes after the starters', () => {
  const advice = adviceFor(db, playing(), m, true);
  assert.strictEqual(advice.state, 'starters');
  assert.deepStrictEqual(advice.others.map((o) => o.id), [m.ids.luden, m.ids.boots]);
});

test('the suggestion comes with the next of the order and one that fits the match', () => {
  const advice = adviceFor(db, playing({ me: { gold: 100 } }), m, false);
  assert.strictEqual(advice.state, 'item');
  assert.strictEqual(advice.main?.id, m.ids.zhonya);
  assert.deepStrictEqual(advice.others.map((o) => o.id), [m.ids.luden, m.ids.heart]);
});

test('with nothing left in the order only the situational items remain', () => {
  const done = model(db, { next: null, owned: ['luden', 'boots', 'zhonya', 'void'] });
  const advice = adviceFor(db, playing(), done, false);
  assert.strictEqual(advice.state, 'done');
  assert.strictEqual(advice.main, null);
  assert.deepStrictEqual(advice.others.map((o) => o.id), [done.ids.heart]);
});

test('picking another option puts the suggestion beside it, and picking it again returns', () => {
  const advice = adviceFor(db, playing(), m, false);
  const picked = focusOn(advice, m.ids.luden);
  assert.strictEqual(picked.suggested, false);
  assert.strictEqual(picked.focus?.id, m.ids.luden);
  assert.deepStrictEqual(picked.others.map((o) => o.id), [m.ids.zhonya, m.ids.heart]);
  assert.strictEqual(focusOn(advice, m.ids.zhonya).suggested, true);
  assert.strictEqual(focusOn(advice, 999999).focus?.id, m.ids.zhonya);
});
