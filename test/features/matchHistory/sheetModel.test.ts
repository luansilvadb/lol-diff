// What the player sheet shows of a player's recent games.
import { test } from 'vitest';
import assert from 'node:assert';
import { figuresOf } from '../../../src/features/matchHistory/figures.ts';
import { accountRows } from '../../../src/features/matchHistory/matchList.ts';
import { sheetStats } from '../../../src/features/matchHistory/sheetModel.ts';
import { game } from './rows.ts';

// Newest first, as stored: twelve games, the three newest won, Ahri the most played.
const games = Array.from({ length: 12 }, (_, i) => game(12 - i, { champ: i < 7 ? 'Ahri' : `C${i}`, win: i < 3 || i > 6 }));

test('the figures are the ones History shows for the same games', () => {
  const stats = sheetStats(games, 'me', 'Ahri');
  assert.deepStrictEqual(stats.figures, figuresOf(accountRows(games, 'me')));
  assert.strictEqual(stats.results.length, 12);
  assert.strictEqual(stats.results.at(-1)?.p.win, true);
  assert.deepStrictEqual(stats.streak, { win: true, n: 3 });
});

test('the champion in this game, the five most played and the ten latest games', () => {
  const stats = sheetStats(games, 'me', 'Ahri');
  assert.deepStrictEqual([stats.onChampion?.games, stats.onChampion?.wins], [7, 3]);
  assert.strictEqual(stats.champions.length, 5);
  assert.strictEqual(stats.champions[0].id, 'Ahri');
  assert.deepStrictEqual(stats.last.map((r) => r.g.id), [12, 11, 10, 9, 8, 7, 6, 5, 4, 3]);
});

test('a champion not played recently and a player without games', () => {
  assert.strictEqual(sheetStats(games, 'me', 'Zed').onChampion, null);
  const none = sheetStats([], 'me', null);
  assert.strictEqual(none.figures.games, 0);
  assert.deepStrictEqual([none.results, none.champions, none.last, none.streak], [[], [], [], null]);
});
