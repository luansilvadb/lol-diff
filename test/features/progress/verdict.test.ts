// A verdict is never better than its number, and a number nobody can vouch for is no verdict.
import { test } from 'vitest';
import assert from 'node:assert';
import { TIE_MARGIN, verdictOf, verdictOfEdge, waitOf } from '../../../src/features/progress/verdict.ts';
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

test('a margin that crosses zero is never shown as a win, whatever the file says', () => {
  assert.strictEqual(verdictOf(lane('passes', 0.9, 1)), 'ties');
  assert.strictEqual(verdictOf(lane('passes', 1, 1)), 'ties');
  assert.strictEqual(verdictOf(lane('passes', 4, 5)), 'measuring');
  assert.strictEqual(verdictOf(lane('passes', -4, 1)), 'loses');
  assert.strictEqual(verdictOf(lane('passes', 1.1, 1)), 'passes');
});

test('a good number does not lift a verdict: the runes or the items may have held it back', () => {
  for (const verdict of ['ties', 'loses', 'measuring'] as const) assert.strictEqual(verdictOf(lane(verdict, 5, 1)), verdict);
});

test('what almost nobody has tried is being measured, never gold and never a tie', () => {
  for (const verdict of ['passes', 'ties', 'loses'] as const) {
    for (const wins of [5, 0, -5]) assert.strictEqual(verdictOf(lane(verdict, wins, 1, 9000, { untried: true })), 'measuring');
  }
});

test('without a number there is no verdict', () => {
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
