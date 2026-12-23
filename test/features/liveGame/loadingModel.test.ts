// Who sits where on the loading screen.
import { test } from 'vitest';
import assert from 'node:assert';
import { laneColumns, loadingSides } from '../../../src/features/liveGame/loadingModel.ts';
import type { RosterEntry } from '../../../src/core/lcu/types.ts';
import { fixture } from '../../helpers.ts';

const player = (puuid: string, team: string, position: string | null) => fixture<RosterEntry>({ puuid, team, position });
const roster = [
  player('a', 'ORDER', 'MIDDLE'), player('b', 'ORDER', 'TOP'),
  player('me', 'CHAOS', 'MIDDLE'), player('c', 'CHAOS', 'JUNGLE'),
];

test('the player\'s team comes first and the opponent is the same position', () => {
  const sides = loadingSides(roster, 'me');
  assert.deepStrictEqual(sides.first.map((p) => p.puuid), ['me', 'c']);
  assert.deepStrictEqual(sides.second.map((p) => p.puuid), ['a', 'b']);
  assert.strictEqual(sides.opponent?.puuid, 'a');
});

test('without a known account the sides are blue and red', () => {
  const sides = loadingSides(roster, null);
  assert.strictEqual(sides.me, null);
  assert.strictEqual(sides.opponent, null);
  assert.deepStrictEqual(sides.first.map((p) => p.puuid), ['a', 'b']);
});

test('columns follow the roles and mark the player\'s', () => {
  const lanes = laneColumns(loadingSides(roster, 'me'));
  assert.deepStrictEqual(lanes.map((l) => l.role), ['TOP', 'JUNGLE', 'MIDDLE', 'BOTTOM', 'SUPPORT']);
  assert.deepStrictEqual(lanes.map((l) => [l.first?.puuid ?? null, l.second?.puuid ?? null]), [[null, 'b'], ['c', null], ['me', 'a'], [null, null], [null, null]]);
  assert.deepStrictEqual(lanes.map((l) => l.mine), [false, false, true, false, false]);
});

test('unknown and repeated positions take the free seats', () => {
  const sides = loadingSides([player('a', 'ORDER', null), player('b', 'ORDER', 'TOP'), player('c', 'ORDER', 'TOP')], null);
  const lanes = laneColumns(sides);
  assert.deepStrictEqual(lanes.map((l) => l.first?.puuid ?? null), ['b', 'a', 'c', null, null]);
  // A column holding only players of another role has no name of its own.
  assert.deepStrictEqual(lanes.map((l) => l.role), ['TOP', null, null, 'BOTTOM', 'SUPPORT']);
});

test('a match without any role has no role names', () => {
  const lanes = laneColumns(loadingSides([player('a', 'ORDER', null)], null));
  assert.ok(lanes.every((l) => l.role === null));
  assert.strictEqual(lanes.length, 5);
});

test('more than five players of a side get extra columns', () => {
  const six = Array.from({ length: 6 }, (_, i) => player(`p${i}`, 'ORDER', null));
  assert.strictEqual(laneColumns(loadingSides(six, null)).length, 6);
});
