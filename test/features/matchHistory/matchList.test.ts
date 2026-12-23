// The list of matches without React or the database: names come from a small table.
import { test } from 'vitest';
import assert from 'node:assert';
import { buildMatchList, SORT_KEYS, type MatchFilters } from '../../../src/features/matchHistory/matchList.ts';
import type { CompactGame } from '../../../src/core/matches/types.ts';
import { fixture } from '../../helpers.ts';

// By name (Ahri, Braum, Zed) the order is the reverse of the ids', so sorting by id would fail.
const NAMES = { a1: 'Zed', b2: 'Braum', c3: 'Ahri' };
const champName = (id) => NAMES[id];

// A list entry: the account's participant is the only one.
const game = (id, { type = 'solo', created = id, duration = 1800, champ = 'a1', win = true, k = 1, d = 1, a = 1 } = {}) =>
  fixture<CompactGame>({ id, type, created, duration, players: [{ puuid: 'me', champ, win, k, d, a }] });

const list = (games: CompactGame[], filters: Partial<MatchFilters> = {}) =>
  buildMatchList(games, 'me', { type: 'all', champ: null, sort: 'new', ...filters }, champName);

const ids = (result: ReturnType<typeof list>) => result.groups.flatMap((group) => group.rows.map((r) => r.g.id));
const grouped = (result: ReturnType<typeof list>) => result.groups.map((group) => [group.key, group.rows.map((r) => r.g.id), group.wins]);
const winsOf = (result: ReturnType<typeof list>) => result.rows.filter((r) => r.p.win).length;

const mixed = [
  game(1, { type: 'aram', champ: 'a1', win: true }),
  game(2, { type: 'solo', champ: 'b2', win: false }),
  game(3, { type: 'flex', champ: 'c3', win: true }),
  game(4, { type: 'solo', champ: 'a1', win: true }),
  game(5, { type: 'solo', champ: 'c3', win: false }),
  game(6, { type: 'aram', champ: 'a1', win: false }),
];

test('the selector keeps its order of sort keys', () => {
  assert.deepStrictEqual([...SORT_KEYS], ['new', 'old', 'kda', 'long', 'champion', 'type']);
});

test('a game where the account cannot be identified is left out of the total and the counts', () => {
  const strangers = fixture<CompactGame>({ id: 9, type: 'aram', created: 9, duration: 1800, players: [{ puuid: 'x' }, { puuid: 'y' }] });
  const result = list([game(1), strangers]);
  assert.strictEqual(result.total, 1);
  assert.strictEqual(result.rows.length, 1);
  assert.deepStrictEqual(result.counts, { solo: 1 });
  assert.deepStrictEqual(ids(result), [1]);
});

test('the total ignores the filters and the counts per type follow only the champion', () => {
  const result = list(mixed, { type: 'aram', champ: 'a1' });
  assert.strictEqual(result.total, 6);
  assert.strictEqual(result.ofChampion, 3);
  assert.deepStrictEqual(result.counts, { aram: 2, solo: 1 });
  assert.strictEqual(result.rows.length, 2);
  assert.deepStrictEqual(list(mixed, { type: 'aram' }).counts, { aram: 2, solo: 3, flex: 1 });
});

test('the type and champion filters apply alone and together', () => {
  assert.deepStrictEqual(ids(list(mixed, { type: 'solo' })), [5, 4, 2]);
  assert.deepStrictEqual(ids(list(mixed, { champ: 'a1' })), [6, 4, 1]);
  const both = list(mixed, { type: 'solo', champ: 'a1' });
  assert.deepStrictEqual(ids(both), [4]);
  assert.strictEqual(both.rows.length, 1);
  assert.strictEqual(winsOf(both), 1);
});

test('new, old, kda and long order the games in one group without a key', () => {
  const games = [
    // KDA 4, 2 (no deaths counts as one) and 3: dividing by zero would put the second first.
    game(1, { created: 20, duration: 900, k: 6, d: 2, a: 2 }),
    game(2, { created: 30, duration: 1500, k: 1, d: 0, a: 1 }),
    game(3, { created: 10, duration: 2400, k: 2, d: 1, a: 1 }),
  ];
  // A different order for each key, so one cannot pass for another.
  const expected = { new: [2, 1, 3], old: [3, 1, 2], kda: [1, 3, 2], long: [3, 2, 1] };
  for (const [sort, order] of Object.entries(expected)) {
    assert.deepStrictEqual(grouped(list(games, { sort })), [[null, order, 3]], sort);
  }
});

test('an unknown sort falls back to newest first', () => {
  const games = [game(1, { created: 20 }), game(2, { created: 30 }), game(3, { created: 10 })];
  assert.deepStrictEqual(grouped(list(games, { sort: 'nope' })), [[null, [2, 1, 3], 3]]);
});

test('champion sorts by the displayed name, newest first, and groups with the wins of each', () => {
  assert.deepStrictEqual(grouped(list(mixed, { sort: 'champion' })), [
    ['c3', [5, 3], 1],
    ['b2', [2], 0],
    ['a1', [6, 4, 1], 2],
  ]);
});

test('type follows the display order of the types, newest first, and groups with the wins of each', () => {
  const result = list(mixed, { sort: 'type' });
  assert.deepStrictEqual(grouped(result), [
    ['solo', [5, 4, 2], 1],
    ['flex', [3], 1],
    ['aram', [6, 1], 1],
  ]);
  assert.strictEqual(winsOf(result), 3);
});

test('an empty list has no groups', () => {
  assert.deepStrictEqual(list([]), { total: 0, ofChampion: 0, counts: {}, rows: [], groups: [] });
  const filteredOut = list(mixed, { type: 'arena', sort: 'type' });
  assert.deepStrictEqual(filteredOut.groups, []);
  assert.strictEqual(filteredOut.total, 6);
});

test('the games received are not reordered', () => {
  for (const sort of SORT_KEYS) {
    const games = mixed.slice();
    list(games, { sort });
    assert.deepStrictEqual(games, mixed, sort);
  }
});
