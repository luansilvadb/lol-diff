// Number formats shared by the views.
import { test } from 'vitest';
import assert from 'node:assert';
import { csPerMin, fmtGoldDiff } from '../../../src/shared/lib/format.ts';

test('a gold lead carries a plus, a deficit a minus and a tie no sign', () => {
  assert.strictEqual(fmtGoldDiff(450), '+450');
  assert.strictEqual(fmtGoldDiff(-450), '-450');
  assert.strictEqual(fmtGoldDiff(0), '0');
});

test('a gold difference in the thousands is shortened and keeps its sign', () => {
  assert.strictEqual(fmtGoldDiff(2340), '+2.3k');
  assert.strictEqual(fmtGoldDiff(-2000), '-2k');
});

test('CS per minute has one decimal', () => {
  assert.strictEqual(csPerMin(150, 1200), '7.5');
});

test('a game under a minute counts as one minute', () => {
  assert.strictEqual(csPerMin(6, 30), '6.0');
});
