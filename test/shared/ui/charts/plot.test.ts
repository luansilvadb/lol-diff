// Geometry of the charts that fill their box.
import { test } from 'vitest';
import assert from 'node:assert';
import { areaPath, endLabelTops, fractionOf, fromZero, keyIndex, leadDomain, linePath, nearestIndex, timeTicks, topOf, valueTicks } from '../../../../src/shared/ui/charts/plot.ts';

test('positions are fractions of the plot', () => {
  assert.strictEqual(fractionOf(5, [0, 10]), 0.5);
  assert.strictEqual(topOf(10, [0, 10]), 0);
  assert.strictEqual(fractionOf(3, [3, 3]), 0);
});

test('lines and areas are drawn in a 1000 by 1000 space', () => {
  assert.strictEqual(linePath([0, 10], [0, 10], [0, 10], [0, 10]), 'M0 1000L1000 0');
  assert.strictEqual(linePath([0, 10], [0, 10], [0, 10], [0, 10], true), 'M0 1000H1000V0');
  assert.strictEqual(areaPath([0, 10], [5, -5], [0, 10], [-10, 10]), 'M0 250L1000 750L1000 500L0 500Z');
  assert.strictEqual(areaPath([], [], [0, 1], [0, 1]), '');
});

test('each side of the lead has the room it needs, to the same scale', () => {
  assert.deepStrictEqual(leadDomain([0, 0]), [-1200, 1200]);
  assert.deepStrictEqual(leadDomain([5000, -5000]), [-6000, 6000]);
  assert.deepStrictEqual(leadDomain([0, 5000]), [0, 6000]);
  assert.deepStrictEqual(leadDomain([-5000]), [-6000, 0]);
  // Small leads are measured against the floor, and a side that led by little keeps its quarter.
  assert.deepStrictEqual(leadDomain([200]), [0, 1200]);
  assert.deepStrictEqual(leadDomain([6000, -10]), [-2400, 7200]);
});

test('counts start at zero', () => {
  assert.strictEqual(fromZero([0, 0])[1], 4 * 1.1);
  assert.strictEqual(fromZero([10])[1], 11);
  assert.strictEqual(fromZero([10], 1000)[1], 1100);
});

test('ticks are whole values and game times leave room for the last one', () => {
  assert.ok(valueTicks(fromZero([0])).every(Number.isInteger));
  assert.deepStrictEqual(valueTicks([0, 9.9]).filter((v) => !Number.isInteger(v)), []);
  assert.deepStrictEqual(timeTicks([30, 1070], 4), [300, 600, 900]);
});

test('end labels keep a line apart and stay inside the plot', () => {
  const [a, b] = endLabelTops(0.5, 0.5);
  assert.ok(Math.abs(b - a - 0.11) < 1e-9);
  const [low, lower] = endLabelTops(1, 1);
  assert.ok(Math.max(low, lower) <= 0.94 + 1e-9);
  assert.deepStrictEqual(endLabelTops(0.2, 0.7), [0.2, 0.7]);
});

test('the cursor goes to the nearest point and moves with the keys', () => {
  assert.strictEqual(nearestIndex(0.4, [0, 5, 10], [0, 10]), 1);
  assert.strictEqual(keyIndex('ArrowLeft', null, 30), 28);
  assert.strictEqual(keyIndex('PageUp', 0, 30), 3);
  assert.strictEqual(keyIndex('End', 2, 30), 29);
  assert.strictEqual(keyIndex('ArrowRight', 29, 30), 29);
  assert.strictEqual(keyIndex('Escape', 4, 30), null);
  assert.strictEqual(keyIndex('a', 4, 30), undefined);
});
