import { test } from 'vitest';
import assert from 'node:assert';
import { buildQuery, pageTarget } from '../../../src/features/builds/pageTarget.ts';

const asked = { championId: 'Ahri', enemyId: 'Zed', role: 'MIDDLE' as const, enemyIds: ['Vi'] };

test('the page of the target champion builds for what was asked', () => {
  assert.deepStrictEqual(pageTarget(asked, 'Ahri', ['SUPPORT']), asked);
});

test('another champion starts without opponent, in its main role', () => {
  assert.deepStrictEqual(pageTarget(asked, 'Lux', ['SUPPORT', 'MIDDLE']), { championId: 'Lux', enemyId: null, role: 'SUPPORT', enemyIds: [] });
});

test('the laner is part of the enemy team, once', () => {
  assert.deepStrictEqual(buildQuery(asked).enemyIds, ['Vi', 'Zed']);
  assert.deepStrictEqual(buildQuery({ ...asked, enemyId: 'Vi' }).enemyIds, ['Vi']);
  assert.deepStrictEqual(buildQuery({ ...asked, enemyId: null }).enemyIds, ['Vi']);
});
