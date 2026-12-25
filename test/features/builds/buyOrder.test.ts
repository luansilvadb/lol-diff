import { test } from 'vitest';
import assert from 'node:assert';
import type { Build } from '../../../src/core/recommendation/generatedTypes.ts';
import { buySteps } from '../../../src/features/builds/buyOrder.ts';
import { fixture } from '../../helpers.ts';

const build = fixture<Build>({
  order: [1, 9, 2, 3, 4],
  boots: { id: 9, upgrade: 10, reasons: [{ key: 'build.bootsSorcerer' }] },
  core: [{ id: 1, stats: ['ap'], reasons: [] }, { id: 2, stats: [], reasons: [{ key: 'build.synPen' }] }],
  later: [{ id: 3, stats: [], reasons: [{ key: 'build.stasis' }] }],
  situational: [{ id: 5, reasons: [] }],
});

test('each step of the order carries why it is there', () => {
  assert.deepStrictEqual(buySteps(build), [
    { id: 1, reasons: [], stats: ['ap'], upgrade: null },
    { id: 9, reasons: [{ key: 'build.bootsSorcerer' }], stats: [], upgrade: 10 },
    { id: 2, reasons: [{ key: 'build.synPen' }], stats: [], upgrade: null },
    { id: 3, reasons: [{ key: 'build.stasis' }], stats: [], upgrade: null },
    // Still being worked out: nothing is said of it.
    { id: 4, reasons: [], stats: [], upgrade: null },
  ]);
});
