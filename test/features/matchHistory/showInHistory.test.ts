// "Open in History": the place is chosen, the player's filters are not touched.
import { test } from 'vitest';
import assert from 'node:assert';
import { DEFAULT_FILTERS } from '../../../src/features/matchHistory/matchList.ts';
import { showInHistory } from '../../../src/features/matchHistory/showInHistory.ts';
import { Navigator, ViewMemory } from '../../../src/shared/lib/Navigator.ts';

test('opening a match keeps the saved filters, even the ones that hide it', () => {
  const memory = new ViewMemory();
  const nav = new Navigator();
  const filters = { type: 'aram', champ: 'Zed', sort: 'kda' };
  memory.set('history.filters', filters);

  showInHistory(memory, nav, { tab: 'matches', match: '42' });

  assert.deepStrictEqual(memory.get('history.filters', DEFAULT_FILTERS), filters);
  assert.strictEqual(memory.get('history.match', null), '42');
  assert.strictEqual(memory.get('history.tab', 'champions'), 'matches');
  assert.strictEqual(nav.current.name, 'history');
});

test('opening a tab closes the match that was open', () => {
  const memory = new ViewMemory();
  memory.set('history.match', '42');
  showInHistory(memory, new Navigator(), { tab: 'learning' });
  assert.strictEqual(memory.get('history.match', 'x'), null);
  assert.strictEqual(memory.get('history.tab', 'matches'), 'learning');
});
