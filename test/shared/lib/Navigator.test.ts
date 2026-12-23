// Views, the sidebar section of each and what the navigator remembers.
import { test } from 'vitest';
import assert from 'node:assert';
import { Navigator, sectionOf, shownView } from '../../../src/shared/lib/Navigator.ts';

test('the steps of a match belong to Now; champions, items and builds to the Library', () => {
  for (const view of ['draft', 'loading', 'live', 'postgame'] as const) assert.strictEqual(sectionOf(view), 'now');
  for (const view of ['champions', 'champion', 'items', 'build'] as const) assert.strictEqual(sectionOf(view), 'library');
  assert.strictEqual(sectionOf('history'), 'history');
  assert.strictEqual(sectionOf('settings'), 'settings');
});

test('it remembers the last step and the last Library choice', () => {
  const nav = new Navigator();
  assert.deepStrictEqual([nav.lastStage, nav.lastLibrary], ['draft', 'champions']);
  nav.navigate('postgame');
  nav.navigate('items');
  nav.navigate('champion', { id: 'Ahri' });
  nav.navigate('history');
  assert.deepStrictEqual([nav.lastStage, nav.lastLibrary], ['postgame', 'items']);
  assert.deepStrictEqual(nav.current, { name: 'history', params: {} });
});

test('without a database Settings is what shows, and what the sidebar marks', () => {
  assert.deepStrictEqual([shownView('draft', false), shownView('draft', true)], ['settings', 'draft']);
  assert.strictEqual(sectionOf(shownView('history', false)), 'settings');
});
