// The order of the champions table.
import { test } from 'vitest';
import assert from 'node:assert';
import { DEFAULT_SORT, nextSort, sortChampions } from '../../../src/features/matchHistory/championSort.ts';
import type { ChampionLine } from '../../../src/features/matchHistory/figures.ts';
import { fixture } from '../../helpers.ts';

const line = (id: string, games: number, winrate: number | null, kp: number | null = null) => fixture<ChampionLine>({ id, games, winrate, kp });
// By name (Ahri, Braum, Zed) the order is the reverse of the ids'.
const NAMES: Record<string, string> = { a1: 'Zed', b2: 'Braum', c3: 'Ahri' };
const lines = [line('a1', 2, 0.5), line('b2', 5, 0.2, 0.6), line('c3', 5, 0.8, 0.4)];
const ids = (column: Parameters<typeof nextSort>[1], descending: boolean) =>
  sortChampions(lines, { column, descending }, (id) => NAMES[id]).map((c) => c.id);

test('the table starts with the most played; a click flips or starts from the best', () => {
  assert.deepStrictEqual(DEFAULT_SORT, { column: 'games', descending: true });
  assert.deepStrictEqual(nextSort(DEFAULT_SORT, 'games'), { column: 'games', descending: false });
  assert.deepStrictEqual(nextSort(DEFAULT_SORT, 'kda'), { column: 'kda', descending: true });
  assert.deepStrictEqual(nextSort(DEFAULT_SORT, 'champion'), { column: 'champion', descending: false });
});

test('sorts by figure and by the displayed name, without touching the input', () => {
  assert.deepStrictEqual(ids('winrate', true), ['c3', 'a1', 'b2']);
  assert.deepStrictEqual(ids('winrate', false), ['b2', 'a1', 'c3']);
  assert.deepStrictEqual(ids('champion', false), ['c3', 'b2', 'a1']);
  // Equal games: by name.
  assert.deepStrictEqual(ids('games', true), ['c3', 'b2', 'a1']);
  assert.deepStrictEqual(lines.map((c) => c.id), ['a1', 'b2', 'c3']);
});

test('an unknown figure stays at the end in both directions', () => {
  assert.deepStrictEqual(ids('kp', true), ['b2', 'c3', 'a1']);
  assert.deepStrictEqual(ids('kp', false), ['c3', 'b2', 'a1']);
});
