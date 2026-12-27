// Views, the sidebar section of each and what the navigator remembers.
import { test } from 'vitest';
import assert from 'node:assert';
import { Navigator, needsPreparation, sectionOf } from '../../../src/shared/lib/Navigator.ts';

test('the steps of a match belong to Now; champions, items and builds to the Library', () => {
  for (const view of ['draft', 'loading', 'live', 'postgame'] as const) assert.strictEqual(sectionOf(view), 'now');
  for (const view of ['champions', 'champion', 'items', 'force', 'build'] as const) assert.strictEqual(sectionOf(view), 'library');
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
  nav.navigate('force');
  assert.strictEqual(nav.lastLibrary, 'force');
});

test('without a database every screen but Settings waits for one', () => {
  for (const view of ['draft', 'loading', 'live', 'postgame', 'history', 'build', 'champions', 'champion', 'items', 'force'] as const) {
    assert.deepStrictEqual([needsPreparation(view, false), needsPreparation(view, true)], [true, false], view);
  }
  assert.strictEqual(needsPreparation('settings', false), false);
});
