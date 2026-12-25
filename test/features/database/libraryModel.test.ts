import { test } from 'vitest';
import assert from 'node:assert';
import type { LearningEntry } from '../../../src/core/history/types.ts';
import { filterChampions, filterItems, isFiltered, itemCategories, poolCards } from '../../../src/features/database/libraryModel.ts';
import { fixture } from '../../helpers.ts';

const champions = [
  { id: 'Ahri', name: 'Ahri', positions: ['MIDDLE'], tags: ['Mage', 'Assassin'] },
  { id: 'MonkeyKing', name: 'Wukong', positions: ['TOP', 'JUNGLE'], tags: ['Fighter'] },
];
const none = { query: '', role: null, tag: null };

test('champions are filtered by role, class and name or id', () => {
  const ids = (f: object) => filterChampions(champions, { ...none, ...f }).map((c) => c.id);

  assert.deepStrictEqual(ids({}), ['Ahri', 'MonkeyKing']);
  assert.deepStrictEqual([ids({ role: 'JUNGLE' }), ids({ tag: 'Assassin' }), ids({ query: 'wuk' }), ids({ query: 'monkey' })],
    [['MonkeyKing'], ['Ahri'], ['MonkeyKing'], ['MonkeyKing']]);
  assert.deepStrictEqual(ids({ role: 'MIDDLE', tag: 'Fighter' }), []);
});

test('a blank search does not count as a filter', () => {
  assert.deepStrictEqual([isFiltered(none), isFiltered({ ...none, query: '  ' }), isFiltered({ ...none, role: 'TOP' })], [false, false, true]);
});

const item = (name: string, category: string, stats: Record<string, number> = {}) => ({ name, nameEn: `${name} EN`, category, features: { stats } });
const items = [item('Zelo', 'legendary', { as: 15 }), item('Ápice', 'legendary', { magicPenFlat: 12 }), item('Botas', 'boots')];

test('items are filtered and sorted by name in the language', () => {
  const names = (f: object) => filterItems(items, { query: '', category: null, stat: null, ...f }, 'pt-BR').map((i) => i.name);

  assert.deepStrictEqual(names({}), ['Ápice', 'Botas', 'Zelo']);
  assert.deepStrictEqual([names({ category: 'legendary', stat: 'as' }), names({ stat: 'magicPen' }), names({ query: 'botas en' })], [['Zelo'], ['Ápice'], ['Botas']]);
});

test('rare categories are offered only when an item has them', () => {
  assert.ok(!itemCategories(items).includes('epic'));
  assert.ok(itemCategories([...items, item('Mejai', 'epic')]).includes('epic'));
  assert.ok(itemCategories(items).includes('trinket'));
});

test('pool cards put the most played first, once each', () => {
  const played = fixture<LearningEntry[]>([{ championId: 'Orianna', win: true }, { championId: 'Orianna', win: false }]);
  const pool = { MIDDLE: ['Ahri', 'Orianna'], TOP: ['Ahri', 'Garen', 'Teemo', 'Sett'] };
  const cards = poolCards(pool, played);

  assert.deepStrictEqual(cards.map((c) => c.id), ['Orianna', 'Ahri', 'Garen', 'Teemo']);
  assert.deepStrictEqual(cards[0], { id: 'Orianna', games: 2, wins: 1 });
  assert.deepStrictEqual(poolCards({ TOP: [] }, played), []);
});
