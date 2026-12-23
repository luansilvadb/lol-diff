// Where the labels of marked instants go.
import { test } from 'vitest';
import assert from 'node:assert';
import { placeMarkers } from '../../../../src/shared/ui/charts/placeMarkers.ts';

test('a label goes right of its line, or left when it would leave the plot', () => {
  assert.deepStrictEqual(placeMarkers([{ x: 0.1, width: 0.2 }, { x: 0.9, width: 0.2 }], 2), [{ side: 'right', row: 0 }, { side: 'left', row: 0 }]);
});

test('labels that would cover each other take another row, and then none', () => {
  const boxes = [{ x: 0.1, width: 0.3 }, { x: 0.2, width: 0.3 }, { x: 0.25, width: 0.3 }];
  assert.deepStrictEqual(placeMarkers(boxes, 2).map((p) => p.row), [0, 1, null]);
});

test('the rows are given out from left to right, whatever the order asked', () => {
  assert.deepStrictEqual(placeMarkers([{ x: 0.3, width: 0.3 }, { x: 0.1, width: 0.3 }], 2).map((p) => p.row), [1, 0]);
});
