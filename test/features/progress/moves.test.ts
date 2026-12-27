// What is told of the last two readings, falls as well as rises.
import { test } from 'vitest';
import assert from 'node:assert';
import { movesOf, type Move } from '../../../src/features/progress/moves.ts';
import { BEFORE, CHAMPIONS, LATEST, lane, reading } from './readings.ts';

const told = (moves: Move[] | null) => moves?.map(({ standing, before, by }) => [standing.id, before, standing.verdict, by]);

test('there is nothing to compare until the second reading', () => {
  assert.strictEqual(movesOf(CHAMPIONS, []), null);
  assert.strictEqual(movesOf(CHAMPIONS, [LATEST]), null);
});

test('another verdict comes first, then an answer that is gone, then another number', () => {
  assert.deepStrictEqual(told(movesOf(CHAMPIONS, [BEFORE, LATEST])), [
    ['Annie', 'ties', 'passes', 1.4],
    // Nobody has tried what is said of her now: the number of before is worth nothing.
    ['Vi', 'passes', 'measuring', null],
    ['Zac', 'loses', 'loses', -0.5],
  ]);
});

test('only the last two count, and a list has five at most', () => {
  const many = CHAMPIONS.map((one) => one.id);
  const all = (wins: number) => Object.fromEntries(many.map((id, i) => [id, { top: lane('passes', wins + i, 0.5, 90000) }]));
  const [first, second, third] = [1, 9, 11].map((wins, i) => reading(`2027-0${i + 1}-01`, all(wins)));
  const moves = movesOf(CHAMPIONS, [first, second, third]);
  assert.strictEqual(moves?.length, 5);
  assert.ok(moves.every((move) => move.by === 2));
});

test('the same reading twice changes nothing', () => {
  assert.deepStrictEqual(movesOf(CHAMPIONS, [LATEST, LATEST]), []);
});
