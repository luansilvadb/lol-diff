// The figures History and the player sheet share.
import { test } from 'vitest';
import assert from 'node:assert';
import { championLines, figuresOf, recentResults, sideChampions } from '../../../src/features/matchHistory/figures.ts';
import { accountRows } from '../../../src/features/matchHistory/matchList.ts';
import { game } from './rows.ts';

const rows = (...games: ReturnType<typeof game>[]) => accountRows(games, 'me');

test('KDA is over the totals, farm per minute and kill participation over the team', () => {
  const f = figuresOf(rows(
    game(1, { k: 6, d: 3, a: 2, cs: 310, duration: 1800, teamKills: 16 }),
    game(2, { k: 0, d: 0, a: 4, cs: 290, duration: 1800, teamKills: 4, win: false }),
  ));
  assert.deepStrictEqual([f.games, f.wins, f.losses, f.winrate], [2, 1, 1, 0.5]);
  assert.strictEqual(f.kda, 4);
  assert.deepStrictEqual([f.k, f.d, f.a], [3, 1.5, 3]);
  assert.strictEqual(f.csm, 10);
  assert.strictEqual(f.kp, 12 / 20);
  assert.strictEqual(f.dpm, 500);
});

test('farm leaves out ARAM unless there is nothing else', () => {
  const rift = game(1, { cs: 240 });
  const aram = game(2, { type: 'aram', cs: 30 });
  assert.strictEqual(figuresOf(rows(rift, aram)).csm, 8);
  assert.strictEqual(figuresOf(rows(aram)).csm, 1);
});

test('remakes and games without the whole team do not distort the figures', () => {
  const remake = game(1, { duration: 200, win: false });
  const listed = game(2, { full: false, k: 9, a: 9 });
  const whole = game(3, { k: 3, a: 3, teamKills: 12 });
  const f = figuresOf(rows(remake, listed, whole));
  assert.strictEqual(f.games, 2);
  assert.strictEqual(f.kp, 0.5);
});

test('no games give no figures', () => {
  const f = figuresOf([]);
  assert.deepStrictEqual([f.games, f.winrate, f.kda, f.csm, f.kp], [0, null, null, null, null]);
});

test('the strip keeps the latest results, the newest last', () => {
  const games = [game(3, { win: true }), game(1, { win: true }), game(2, { win: false }), game(4, { duration: 100, win: false })];
  const wins = (limit?: number) => recentResults(rows(...games), limit).map((r) => r.p.win);
  assert.deepStrictEqual(wins(), [true, false, true]);
  assert.deepStrictEqual(wins(2), [false, true]);
  // Each bar tells its champion and date, so the strip keeps the games themselves.
  assert.deepStrictEqual(recentResults(rows(...games), 2).map((r) => r.g.id), [2, 3]);
});

test('champion lines go from the most played, then the most won', () => {
  const lines = championLines(rows(
    game(1, { champ: 'Lux', win: false }), game(2, { champ: 'Zed' }), game(3, { champ: 'Ahri', win: false }), game(4, { champ: 'Ahri' }),
  ));
  assert.deepStrictEqual(lines.map((c) => [c.id, c.games, c.wins]), [['Ahri', 2, 1], ['Zed', 1, 1], ['Lux', 1, 0]]);
});

test('the side panel always shows the champion filtering the list', () => {
  const lines = championLines(rows(...['A', 'B', 'C', 'D', 'E'].map((champ, i) => game(i + 1, { champ }))));
  const ids = (chosen: string | null) => sideChampions(lines, chosen, 3).map((c) => c.id);
  assert.deepStrictEqual(ids(null), ['A', 'B', 'C']);
  assert.deepStrictEqual(ids('B'), ['A', 'B', 'C']);
  assert.deepStrictEqual(ids('E'), ['A', 'B', 'E']);
  assert.deepStrictEqual(ids('Unknown'), ['A', 'B', 'C']);
});
