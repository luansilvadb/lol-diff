// Lane against lane, with nobody left out.
import { test } from 'vitest';
import assert from 'node:assert';
import { byLane, laneRows } from '../../../src/features/liveGame/laneRows.ts';
import { player } from './players.ts';

const names = (rows: ReturnType<typeof laneRows>) => rows.map((r) => [r.role, r.ally?.name ?? null, r.enemy?.name ?? null]);

test('rows follow the lanes and skip the empty ones', () => {
  const rows = laneRows([player('mid', { position: 'MIDDLE' }), player('top', { position: 'TOP' })], [player('zed', { position: 'MIDDLE' })]);
  assert.deepStrictEqual(names(rows), [['TOP', 'top', null], ['MIDDLE', 'mid', 'zed']]);
});

test('players without a lane are paired in order below', () => {
  const rows = laneRows([player('a'), player('b')], [player('x')]);
  assert.deepStrictEqual(names(rows), [[null, 'a', 'x'], [null, 'b', null]]);
});

test('a repeated lane keeps both players', () => {
  const rows = laneRows([player('a', { position: 'TOP' }), player('b', { position: 'TOP' })], []);
  assert.deepStrictEqual(names(rows), [['TOP', 'a', null], [null, 'b', null]]);
});

test('a list sorts by lane with unknown lanes last', () => {
  const list = byLane([player('none'), player('sup', { position: 'SUPPORT' }), player('top', { position: 'TOP' })]);
  assert.deepStrictEqual(list.map((p) => p.name), ['top', 'sup', 'none']);
});
