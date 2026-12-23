import { test } from 'vitest';
import assert from 'node:assert';
import type { Role } from '../../../src/core/data/types.ts';
import { inLaneOrder } from '../../../src/features/champSelect/laneOrder.ts';

const member = (cellId: number, role: Role | null) => ({ cellId, championId: null, role });

test('players keep their lane and empty lanes stay empty', () => {
  const slots = inLaneOrder([member(1, 'SUPPORT'), member(2, 'TOP')]);

  assert.deepStrictEqual(slots.map((s) => s.member?.cellId ?? null), [2, null, null, null, 1]);
});

test('players without a lane, or with a taken one, fill the free lanes in order', () => {
  const slots = inLaneOrder([member(1, null), member(2, 'MIDDLE'), member(3, 'MIDDLE'), member(4, null)]);

  assert.deepStrictEqual(slots.map((s) => [s.role, s.member?.cellId ?? null]), [['TOP', 1], ['JUNGLE', 3], ['MIDDLE', 2], ['BOTTOM', 4], ['SUPPORT', null]]);
});
