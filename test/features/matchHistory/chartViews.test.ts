// The match chart: which charts are offered, which one shows and what is read at a moment.
import { test } from 'vitest';
import assert from 'node:assert';
import { leadReading, offeredViews, shownView } from '../../../src/features/matchHistory/chartViews.ts';
import type { GoldViews } from '../../../src/features/matchHistory/goldViews.ts';

const views: GoldViews = {
  items: [[0, 0], [5, 300]],
  team: [[0, 0], [1, -90], [2, 2350]],
  duel: { lead: [[0, 0], [1, 100]], amounts: [{ mine: 500, theirs: 500 }, { mine: 1100, theirs: 1000 }], rival: 'Zed' },
};
const none: GoldViews = { items: null, team: null, duel: null };

test('only the charts with data are offered, in the switcher order', () => {
  assert.deepStrictEqual(offeredViews(views, true), ['items', 'team', 'duel', 'damage']);
  assert.deepStrictEqual(offeredViews({ ...none, team: views.team }, false), ['team']);
  assert.deepStrictEqual(offeredViews(none, false), []);
});

test('the chosen chart shows while offered, else the first', () => {
  assert.strictEqual(shownView('duel', ['items', 'duel']), 'duel');
  assert.strictEqual(shownView('damage', ['items', 'duel']), 'items');
  assert.strictEqual(shownView(null, ['team']), 'team');
  assert.strictEqual(shownView(null, []), null);
});

test('with nothing picked the reading is of the last moment', () => {
  assert.deepStrictEqual(leadReading(views, 'team', null, 'pt-BR'), { points: views.team, index: null, moment: '2:00', pair: '', value: '+2.350', tone: 'ahead' });
});

test('the duel also reads both amounts at the picked moment', () => {
  assert.deepStrictEqual(leadReading(views, 'duel', 0, 'en'), { points: views.duel!.lead, index: 0, moment: '0:00', pair: '500 x 500', value: '0', tone: '' });
});

test('a point picked beyond a shorter line stays on its end', () => {
  assert.strictEqual(leadReading(views, 'items', 9, 'en')!.index, 1);
});

test('no gold lead for damage or without any chart', () => {
  assert.strictEqual(leadReading(views, 'damage', 1, 'en'), null);
  assert.strictEqual(leadReading(none, null, null, 'en'), null);
});
