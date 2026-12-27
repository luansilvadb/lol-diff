// The rule of the draft: a champion only pointed at does not count. A whole champion select, as the
// client tells it, on the screen that asks the engine (needs `npm run fetch-data`).
import { act } from 'react';
import { test, vi } from 'vitest';
import assert from 'node:assert';
import type { LcuEvent } from '../../../src/core/lcu/types.ts';
import type { DraftInput } from '../../../src/features/builds/EngineService.ts';
import { EngineService } from '../../../src/features/builds/index.ts';
import { ChampSelectService } from '../../../src/features/champSelect/index.ts';
import { useDraft } from '../../../src/features/champSelect/hooks/useDraft.ts';
import { useDraftSource } from '../../../src/features/champSelect/hooks/useDraftSource.ts';
import { ClientService } from '../../../src/features/client/index.ts';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { MatchHistoryService } from '../../../src/features/matchHistory/index.ts';
import { SettingsService } from '../../../src/features/settings/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { Store } from '../../../src/shared/lib/Store.ts';
import { ClientSelect, TURNS } from '../../core/lcu/clientSelect.ts';
import { fakeLanes } from '../../core/lcu/fakeLanes.ts';
import { fixture, loadDatabase } from '../../helpers.ts';
import { renderHook } from '../../renderHook.ts';
import { fakeEngine } from '../builds/fakeEngine.ts';

const ME = 2;
// By seat, the two champions each one points at; the second is the one they confirm.
const POINTED: [string, string][] = [
  ['Malphite', 'Garen'], ['Viego', 'LeeSin'], ['Ahri', 'Ahri'], ['Caitlyn', 'Jinx'], ['Leona', 'Thresh'],
  ['Syndra', 'Darius'], ['Orianna', 'Vi'], ['Viktor', 'Zed'], ['Ashe', 'Kaisa'], ['Annie', 'Lulu'],
];
const db = loadDatabase();
const settled = () => new Promise((resolve) => { setTimeout(resolve, 0); });

async function champSelect() {
  let emit = (_event: LcuEvent) => {};
  const none = () => Promise.reject(new Error('not answered'));
  const connection = { start() {}, onStatus() {}, onEvent(fn: typeof emit) { emit = fn; }, get: none, request: none };
  const { engine, data } = fakeEngine();
  const questions = vi.spyOn(engine, 'draftFocus');
  const registry = new ServiceRegistry();
  registry.add(EngineService, engine);
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }) }));
  registry.add(MatchHistoryService, fixture<MatchHistoryService>({ store: new Store({}) }));
  registry.add(SettingsService, fixture<SettingsService>({ store: new Store({}) }));
  const client = registry.add(ClientService, new ClientService(connection, () => db, () => null, fakeLanes(db)));
  registry.add(ChampSelectService, new ChampSelectService(client)).init();
  const select = new ClientSelect(db, ME);
  const send = () => act(async () => { emit({ uri: '/lol-champ-select/v1/session', eventType: 'Update', data: select.session() }); await settled(); });
  await send();
  const hook = await renderHook(() => { const { source, model } = useDraftSource(); return useDraft(source, model); }, registry);
  let told = 0;
  const seatIn = ({ value }: typeof hook.current, cell: number) => [...value!.model.allies, ...value!.model.enemies].find((m) => m.cellId === cell)!;
  return {
    select,
    tell: () => { told = hook.renders.length; return send(); },
    get asked() { return questions.mock.calls.length; },
    // Everybody but the player in the last question.
    get others() {
      const [{ allies, enemies }] = questions.mock.lastCall as [DraftInput, ...unknown[]];
      return [...allies.filter((seat) => !seat.isMe), ...enemies].map((seat) => seat.championId).sort();
    },
    seat(cell: number) {
      const { championId, hovering } = seatIn(hook.current, cell);
      return [championId, hovering];
    },
    // The champions the seat went through since the client last spoke.
    seen: (cell: number) => [...new Set(hook.renders.slice(told).map((frame) => seatIn(frame, cell).championId))],
  };
}

test('rule: a champion only pointed at does not count, and a draft of ten picks asks the engine ten times', async () => {
  const draft = await champSelect();
  const { select, tell } = draft;
  for (const cell of [0, 1, 3, 4]) { select.intend(cell, POINTED[cell][0]); await tell(); }
  const opening = draft.asked;
  const confirmed: string[] = [];
  for (const turn of TURNS) {
    for (const champion of [0, 1]) for (const cell of turn) {
      select.point(cell, POINTED[cell][champion]);
      await tell();

      assert.deepStrictEqual(draft.seat(cell), [POINTED[cell][champion], true]);
      assert.deepStrictEqual(draft.others, [...confirmed].sort(), `${POINTED[cell][champion]} is not in the question`);
    }
    for (const cell of turn) {
      select.confirm(cell, POINTED[cell][1]);
      if (cell !== ME) confirmed.push(POINTED[cell][1]);
      await tell();

      assert.deepStrictEqual(draft.seat(cell), [POINTED[cell][1], false]);
      assert.deepStrictEqual(turn.map(draft.seen), turn.map((one) => [POINTED[one][1]]), 'nobody blinks while the answer is on its way');
      assert.deepStrictEqual(draft.others, [...confirmed].sort(), `${POINTED[cell][1]} is in the question`);
    }
  }

  // The first one is about the draft with nobody in it.
  assert.deepStrictEqual([opening, draft.asked - opening], [1, 10]);
});

test('champions traded after they are confirmed are one more question', async () => {
  const draft = await champSelect();
  for (const cell of TURNS.flat()) draft.select.confirm(cell, POINTED[cell][1]);
  await draft.tell();
  const before = draft.asked;
  draft.select.trade(3, 4);
  await draft.tell();

  assert.deepStrictEqual([draft.asked - before, draft.seat(3), draft.seat(4)], [1, ['Thresh', false], ['Jinx', false]]);
});
