// The engine's verdict stays authoritative; missing figures and untried builds have no answer.
import { test } from 'vitest';
import assert from 'node:assert';
import { TIE_MARGIN, verdictOf, verdictOfEdge, waitOf } from '../../../src/features/progress/verdict.ts';
import { MEASURED } from './measured.ts';
import { lane } from './readings.ts';

test('a number passes or loses only when its whole margin is on that side of zero', () => {
  assert.strictEqual(verdictOfEdge({ wins: 1.2, margin: 1.1 }), 'passes');
  assert.strictEqual(verdictOfEdge({ wins: -1.2, margin: 1.1 }), 'loses');
  for (const wins of [1.1, 0.2, 0, -1.1]) assert.strictEqual(verdictOfEdge({ wins, margin: 1.1 }), 'ties', `${wins}`);
});

test('with a wide margin a number that may be zero is still being measured', () => {
  assert.strictEqual(verdictOfEdge({ wins: 1, margin: TIE_MARGIN }), 'ties');
  assert.strictEqual(verdictOfEdge({ wins: 1, margin: TIE_MARGIN + 0.01 }), 'measuring');
});

test('a passing verdict may depend on the runes while its item interval crosses zero', () => {
  const found = lane('passes', 0.9, 1, 9000, { runes_wins: 2, runes_margin: 0.5 });
  assert.strictEqual(verdictOf(found), 'passes');
  assert.strictEqual(verdictOf(lane('ties', 5, 1)), 'ties');
});

test('a number does not replace the verdict that includes both parts', () => {
  for (const verdict of ['ties', 'loses', 'measuring'] as const) assert.strictEqual(verdictOf(lane(verdict, 5, 1)), verdict);
});

test('what almost nobody has tried is being measured, never gold and never a tie', () => {
  for (const verdict of ['passes', 'ties', 'loses'] as const) {
    for (const wins of [5, 0, -5]) assert.strictEqual(verdictOf(lane(verdict, wins, 1, 9000, { untried: true })), 'measuring');
  }
});

test('the figure of either part holds each verdict of what coach progress writes', () => {
  const found = Object.entries(MEASURED.champions).map(([id, lanes]) => [id, verdictOf(lanes.middle)]);
  assert.deepStrictEqual(Object.fromEntries(found), {
    ItemsPass: 'passes', ItemsTie: 'ties', ItemsLose: 'loses',
    RunesPass: 'passes', RunesTie: 'ties', RunesLose: 'loses',
    Both: 'passes', Neither: 'measuring',
  });
  const runes = { verdict: 'loses', runes_wins: -5, runes_margin: 1, matches: 900 } as const;
  assert.strictEqual(verdictOf(runes), 'loses');
  assert.strictEqual(verdictOf({ ...runes, untried: true }), 'measuring');
});

test('without a whole figure of either part there is no verdict', () => {
  assert.strictEqual(verdictOf(null), 'measuring');
  assert.strictEqual(verdictOf({ verdict: 'passes', matches: 9000 }), 'measuring');
  assert.strictEqual(verdictOf({ verdict: 'ties', wins: 0, matches: 9000 }), 'measuring');
});

test('the wait goes by how fast a margin shrinks, and only where matches are what is missing', () => {
  // Half the margin takes four times the matches.
  assert.deepStrictEqual(waitOf(lane('measuring', 1, 6, 500)), { needed: 2000, missing: 1500, share: 0.25 });
  // About as many as are missing, never none.
  assert.strictEqual(waitOf(lane('measuring', 1, 4.68, 452))?.missing, 650);
  assert.strictEqual(waitOf(lane('measuring', 1, 3.001, 1099))?.missing, 50);
  assert.strictEqual(waitOf(lane('measuring', 1, 2, 500)), null);
  assert.strictEqual(waitOf(lane('measuring', 1, 6, 500, { untried: true })), null);
  assert.strictEqual(waitOf(lane('measuring', 0, 6, 0)), null);
  assert.strictEqual(waitOf(null), null);
});
