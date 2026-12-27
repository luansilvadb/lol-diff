// Only the latest deduction of lanes counts, and a failed one keeps what is on screen.
import { test } from 'vitest';
import assert from 'node:assert';
import { DraftLanes, type InferRoles } from '../../../src/core/lcu/DraftLanes.ts';
import type { SessionDraft } from '../../../src/core/lcu/champselect.ts';
import type { Draft } from '../../../src/core/lcu/types.ts';
import { fixture, loadDatabase } from '../../helpers.ts';
import { fakeLanes } from './fakeLanes.ts';

const session = fixture<SessionDraft>({ gameId: 1, myTeam: [], theirTeam: [] });

test('an answer overtaken by a later question, or dropped, is not given', async () => {
  const pending: ((teams: Parameters<Awaited<InferRoles>>[0] extends never ? never : object[]) => void)[] = [];
  const lanes = new DraftLanes(() => new Promise((resolve) => { pending.push(resolve as never); }));
  const first = lanes.of(session, null, null);
  const second = lanes.of(session, 'TOP', null);
  pending[1]([{ 5: 'TOP' }, { 0: 'MIDDLE' }]);
  pending[0]([{}, {}]);
  assert.deepStrictEqual([await first, await second], [null, { enemyRoles: { 5: 'TOP' }, allyRoles: { 0: 'MIDDLE' } }]);

  const third = lanes.of(session, null, null);
  lanes.drop();
  pending[2]([{}, {}]);
  assert.strictEqual(await third, null);
});

test('without an answer the lanes of the same champion select stand', async () => {
  const lanes = new DraftLanes(() => Promise.reject(new Error('no database')));
  const shown = fixture<Draft>({ gameId: 1, enemyRoles: { 5: 'TOP' }, allyRoles: { 0: 'MIDDLE' } });
  assert.deepStrictEqual(await lanes.of(session, null, shown), { enemyRoles: { 5: 'TOP' }, allyRoles: { 0: 'MIDDLE' } });
  assert.deepStrictEqual(await lanes.of(session, null, { ...shown, gameId: 2 }), { enemyRoles: {}, allyRoles: {} });
});

test('whoever only points at a champion takes one of the lanes left, and moves nobody confirmed', async () => {
  const db = loadDatabase();
  const seat = (cellId: number, championId: string | null, hoverId: string | null = null) => ({ cellId, championId, hoverId, role: null });
  const enemies = (...theirTeam: object[]) => fixture<SessionDraft>({ gameId: 1, myTeam: [], theirTeam });
  const lanes = new DraftLanes(fakeLanes(db));
  // Both are mid laners, and the one who points comes first.
  const pointing = await lanes.of(enemies(seat(5, null, 'Ahri'), seat(6, 'Annie')), null, null);
  const confirmed = await lanes.of(enemies(seat(5, null), seat(6, 'Annie')), null, null);

  assert.deepStrictEqual([confirmed!.enemyRoles, pointing!.enemyRoles[6]], [{ 6: 'MIDDLE' }, 'MIDDLE']);
  assert.ok(pointing!.enemyRoles[5] && pointing!.enemyRoles[5] !== 'MIDDLE');
});

test('an ally the client gave a lane keeps it, whatever champion they point at', async () => {
  const myTeam = [{ cellId: 0, championId: null, hoverId: 'Jinx', role: 'TOP' }];
  // The enemy has no lane yet, so the lanes are deduced once more for who points.
  const theirTeam = [{ cellId: 5, championId: null, hoverId: 'Zed', role: null }];
  const lanes = await new DraftLanes(fakeLanes(loadDatabase())).of(fixture<SessionDraft>({ gameId: 1, myTeam, theirTeam }), null, null);

  assert.deepStrictEqual(lanes, { allyRoles: { 0: 'TOP' }, enemyRoles: { 5: 'MIDDLE' } });
});
