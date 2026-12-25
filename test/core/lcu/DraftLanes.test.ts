// Only the latest deduction of lanes counts, and a failed one keeps what is on screen.
import { test } from 'vitest';
import assert from 'node:assert';
import { DraftLanes, type InferRoles } from '../../../src/core/lcu/DraftLanes.ts';
import type { SessionDraft } from '../../../src/core/lcu/champselect.ts';
import type { Draft } from '../../../src/core/lcu/types.ts';
import { fixture } from '../../helpers.ts';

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
