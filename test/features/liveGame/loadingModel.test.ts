// Who sits where on the loading screen.
import { test } from 'vitest';
import assert from 'node:assert';
import { laneColumns, loadingQuery, loadingSides } from '../../../src/features/liveGame/loadingModel.ts';
import type { RosterEntry } from '../../../src/core/lcu/types.ts';
import { fixture } from '../../helpers.ts';

const player = (puuid: string, team: string, position: string | null) => fixture<RosterEntry>({ puuid, championId: `champion-${puuid}`, team, position });
const roster = [
  player('a', 'ORDER', 'MIDDLE'), player('b', 'ORDER', 'TOP'),
  player('me', 'CHAOS', 'MIDDLE'), player('c', 'CHAOS', 'JUNGLE'),
];

const asked = (puuid: string, position: string) => ({ championId: `champion-${puuid}`, role: position });

test('the player\'s team comes first and the engine is asked about the other one as enemies', () => {
  const sides = loadingSides(roster, 'me');
  assert.deepStrictEqual(sides.first.map((p) => p.puuid), ['me', 'c']);
  assert.deepStrictEqual(sides.second.map((p) => p.puuid), ['a', 'b']);

  const { request, opponentAt } = loadingQuery(sides);
  assert.deepStrictEqual(request.team, {
    me: asked('me', 'MIDDLE'), allies: [asked('c', 'JUNGLE')], enemies: [asked('a', 'MIDDLE'), asked('b', 'TOP')],
  });
  // The engine names the lane opponent by their place in that list.
  assert.deepStrictEqual([0, 1, 2, null].map((i) => opponentAt(i)?.puuid ?? null), ['a', 'b', null, null]);
});

test('without a known account the sides are blue and red', () => {
  const sides = loadingSides(roster, null);
  assert.strictEqual(sides.me, null);
  assert.deepStrictEqual(sides.first.map((p) => p.puuid), ['a', 'b']);
  // Nobody is the player, so the engine has no position to find an opponent by.
  const { request } = loadingQuery(sides);
  assert.deepStrictEqual([request.team.me, request.team.allies, request.team.enemies.length], [{}, [], 4]);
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
