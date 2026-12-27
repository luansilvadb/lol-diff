// Where the moments of a champion are drawn.
import { test } from 'vitest';
import assert from 'node:assert';
import { averageLabel, barHeight, CHART, chartPoints } from '../../../src/features/force/chart.ts';

const points = (...values: number[]) => chartPoints(values.map((value) => [value, 1]), 8);

test('above the average is above its line, below is under it, with the margin around each point', () => {
  const [up, down, even] = points(4, -4, 0);

  assert.ok(up.y < CHART.middle && up.above);
  assert.ok(down.y > CHART.middle && !down.above);
  assert.deepStrictEqual([even.y, even.above], [CHART.middle, false]);
  for (const p of [up, down, even]) assert.ok(p.top < p.y && p.y < p.bottom);
});

test('the largest value of the lane still fits, over the minutes', () => {
  const [top, bottom] = points(7, -7);
  assert.ok(top.top >= 0);
  assert.ok(bottom.bottom < CHART.height - 20);
});

test('no value is written on the line of the average', () => {
  for (let value = -8; value <= 8; value += 0.1) {
    const [{ labelY }] = points(value);
    // A line of 13px letters stands on labelY.
    assert.ok(labelY <= CHART.middle - 2 || labelY - 10 >= CHART.middle - 1, `${value}: ${labelY}`);
  }
});

test('the name of the line stays away from the first value', () => {
  assert.ok(averageLabel(points(0.3, 5)).y > CHART.middle);
  assert.ok(averageLabel(points(-0.3, 5)).y < CHART.middle);
});

test('a small bar has something to show for any value and never more than its half', () => {
  assert.deepStrictEqual([barHeight(0, 8), barHeight(-4, 8), barHeight(8, 8), barHeight(20, 8)], [2, 5, 8, 8]);
});
