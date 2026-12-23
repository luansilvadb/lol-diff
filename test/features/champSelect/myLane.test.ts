// The player is always shown in the lane the screen says is theirs, and the counters, the lane
// opponent and the plan use that same lane: from the client's champion select to the team column
// (needs `npm run fetch-data`).
import { test, vi } from 'vitest';
import assert from 'node:assert';
import { ROLES, type Role } from '../../../src/core/data/types.ts';
import { LcuWatcher } from '../../../src/core/lcu/LcuWatcher.ts';
import type { LcuEvent } from '../../../src/core/lcu/types.ts';
import { counterQuery, liveModel, opponentOf, teamQuery } from '../../../src/features/champSelect/draftModel.ts';
import { inLaneOrder } from '../../../src/features/champSelect/laneOrder.ts';
import type { ManualDraft } from '../../../src/features/champSelect/types.ts';
import type { GameData } from '../../../src/features/database/index.ts';
import { fixture, loadDatabase } from '../../helpers.ts';

const db = loadDatabase();
const keyOf = (id: string | null) => (id ? Number(db.byId[id].key) : 0);
const data = fixture<GameData>({ champ: (id: string) => db.byId[id] });

// A mid laner comes before the player in the client's list; the player is still picking.
const ALLIES = ['Annie', 'LeeSin', null, 'Jinx', 'Thresh'];
const ME = 2;
const CLIENT_LANES = ['top', 'jungle', 'middle', 'bottom', 'utility'];

async function screen(chosen: Role, positions: string[] = []) {
  let emit = (_event: LcuEvent) => {};
  const none = () => Promise.reject(new Error('not answered'));
  const lcu = { start() {}, onStatus() {}, onEvent(fn: (event: LcuEvent) => void) { emit = fn; }, get: none, request: none };
  const watcher = new LcuWatcher({ lcu, getDb: () => db, send: () => {} });
  watcher.setMyRole(chosen);
  emit({
    uri: '/lol-champ-select/v1/session', eventType: 'Update',
    data: {
      gameId: 1, localPlayerCellId: ME, actions: [],
      myTeam: ALLIES.map((id, cellId) => ({ cellId, championId: keyOf(id), assignedPosition: positions[cellId] ?? '' })),
      theirTeam: [{ cellId: 5, championId: keyOf('Zed') }],
    },
  });
  await vi.waitFor(() => assert.ok(watcher.draft));
  const manual = fixture<ManualDraft>({ myRole: chosen });
  const model = liveModel(watcher.draft!, manual);
  const slots = inLaneOrder(model.allies);
  return {
    model,
    mine: slots.find((s) => s.member?.isMe)!.role,
    lanes: Object.fromEntries(slots.map((s) => [s.role, s.member?.championId ?? null])),
  };
}

test('an ally deduced into the lane of the player leaves it to the player', async () => {
  const { model, mine, lanes } = await screen('MIDDLE');

  assert.deepStrictEqual([model.myRole, mine, lanes.MIDDLE], ['MIDDLE', 'MIDDLE', null]);
  assert.ok(Object.values(lanes).includes('Annie'));
  assert.deepStrictEqual(model.allies.filter((a) => a.role === 'MIDDLE').map((a) => a.cellId), [ME]);
});

test('with nobody assigned, the player holds whichever lane is chosen and the allies the rest', async () => {
  for (const chosen of ROLES) {
    const { model, mine } = await screen(chosen);
    const picked = model.allies.filter((a) => a.championId).map((a) => a.role);

    assert.deepStrictEqual([model.myRole, mine, model.roleFixed], [chosen, chosen, false], chosen);
    assert.deepStrictEqual([picked.includes(chosen), new Set(picked).size], [false, 4], chosen);
  }
});

test('the counters, the lane opponent and the plan use the lane the player is shown in', async () => {
  const { model, mine } = await screen('MIDDLE');
  const opponent = opponentOf(data, model, null);

  assert.deepStrictEqual([counterQuery(model, opponent).role, teamQuery(model, null).me.role, opponent], [mine, mine, 'Zed']);
  assert.ok(teamQuery(model, null).allies.every((a) => a.role !== mine));
});

test('the lane the client assigns wins over the one chosen', async () => {
  const { model, mine, lanes } = await screen('SUPPORT', CLIENT_LANES);

  assert.deepStrictEqual([model.myRole, mine, model.roleFixed], ['MIDDLE', 'MIDDLE', true]);
  assert.deepStrictEqual([lanes.TOP, lanes.SUPPORT], ['Annie', 'Thresh']);
  assert.ok(model.allies.every((a) => !a.inferred));
});
