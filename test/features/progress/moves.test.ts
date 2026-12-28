// What changed in confidence, including a compact historical reading.
import { test } from 'vitest';
import assert from 'node:assert';
import type { ProgressReading } from '../../../src/core/data/types.ts';
import { movesOf } from '../../../src/features/progress/moves.ts';
import { moveText } from '../../../src/features/progress/text.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { BEFORE, CHAMPIONS, LATEST, lane, reading } from './readings.ts';

const told = (moves: ReturnType<typeof movesOf>) => moves?.map(({ standing, from, to }) => [standing.id, from, to]);

test('there is nothing to compare until the second reading', () => {
  assert.strictEqual(movesOf(CHAMPIONS, []), null);
  assert.strictEqual(movesOf(CHAMPIONS, [LATEST]), null);
});

test('a new confidence, a changed number, and a lost answer get clear words', () => {
  assert.deepStrictEqual(told(movesOf(CHAMPIONS, [BEFORE, LATEST])), [
    // Olaf tied both times: there is nothing to tell.
    ['Annie', 50, 99], ['Vi', 99, null],
  ]);
});

test('only the last two count, and a list has five at most', () => {
  const all = (verdict: 'ties' | 'passes', wins: number) => Object.fromEntries(CHAMPIONS.map(({ id }) => [id, { top: lane(verdict, wins, 1, 90000) }]));
  const [first, second, third] = ([['ties', 0.1], ['passes', 1.1], ['passes', 3]] as const)
    .map(([verdict, wins], i) => reading(`2027-0${i + 1}-01`, all(verdict, wins)));
  const moves = movesOf(CHAMPIONS, [first, second, third]);
  assert.strictEqual(moves?.length, 5);
  assert.ok(moves.every((move) => move.from === 98 && move.to === 99));
});

test('compact history keeps the item and rune figures the reader needs', () => {
  const compact = {
    at: '2027-01-10',
    champions: { Annie: { middle: ['ties', 0.94, 1.2, null, null] } },
  } as unknown as ProgressReading;
  assert.deepStrictEqual(told(movesOf(CHAMPIONS, [compact, LATEST])?.filter(({ standing }) => standing.id === 'Annie') ?? null), [['Annie', 50, 99]]);
});

test('the same confidence twice changes nothing', () => {
  assert.deepStrictEqual(movesOf(CHAMPIONS, [LATEST, LATEST]), []);
});

test('a first answer is told after "now", a tie with a phrase of its own', () => {
  const [{ standing }] = movesOf(CHAMPIONS, [BEFORE, LATEST]) ?? [];
  const said = (lang: string) => [50, 99].map((to) => moveText({ standing, from: null, to }, new Translator(lang).t));
  assert.deepStrictEqual(said('pt-BR'), ['agora é empate', 'agora 99%']);
  assert.deepStrictEqual(said('en'), ['now a tie', 'now 99%']);
});
