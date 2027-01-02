// The details window is prepared before it opens: what the player does meanwhile comes first.
import { test } from 'vitest';
import assert from 'node:assert';
import { act } from 'react';
import { Answers } from '../../../src/features/builds/Answers.ts';
import { EngineService } from '../../../src/features/builds/index.ts';
import { ChampSelectService } from '../../../src/features/champSelect/ChampSelectService.ts';
import { useDetails } from '../../../src/features/champSelect/hooks/useDetails.tsx';
import { ClientService } from '../../../src/features/client/index.ts';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { Store } from '../../../src/shared/lib/Store.ts';
import { ModalController } from '../../../src/shared/ui/overlays/ModalController.tsx';
import { fixture } from '../../helpers.ts';
import { deferred, renderHook } from '../../renderHook.ts';

const EMPTY = [null, null, null, null, null];

// A draft set by hand; the engine answers about each champion when the test says.
async function draft() {
  const registry = new ServiceRegistry();
  const modal = registry.add(ModalController, new ModalController());
  const data = { champ: () => null, champName: (id: string) => id };
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }) }));
  registry.add(ClientService, fixture<ClientService>({ store: new Store({ draft: null }) }));
  const manual = { source: null, opponent: null, preview: null, myRole: 'MIDDLE', myTeam: EMPTY, theirTeam: EMPTY, myBans: [], theirBans: [] };
  const choices = new Store(manual);
  registry.add(ChampSelectService, fixture<ChampSelectService>({ store: choices }));
  const asked: Record<string, ReturnType<typeof deferred<unknown>>> = {};
  registry.add(EngineService, fixture<EngineService>({
    answers: new Answers(), depends: () => '1', draftBoard: async () => ({ opponent: null, all: [] }),
    draftFocus: (_input: unknown, focus: string) => (asked[focus] = deferred<unknown>()).promise,
  }));
  const hook = await renderHook(useDetails, registry);
  return {
    choose: (preview: string) => act(async () => { choices.set({ preview }); }),
    leave: hook.unmount,
    click: (championId: string) => act(async () => { hook.current(championId); }),
    answer: (championId: string) => act(async () => { asked[championId].resolve({ build: null }); }),
    shown: () => modal.store.get().modal?.title ?? null,
  };
}

test('the window is of the champion clicked last, even if an earlier one is answered after', async () => {
  const { click, answer, shown } = await draft();
  await click('Ahri');
  assert.strictEqual(shown(), null);
  await click('Lux');
  await answer('Lux');
  assert.strictEqual(shown(), 'Lux');
  await answer('Ahri');

  assert.strictEqual(shown(), 'Lux');
});

test('another champion chosen on the draft before the answer drops the window', async () => {
  const { click, choose, answer, shown } = await draft();
  await click('Ahri');
  await choose('Lux');
  await answer('Ahri');

  assert.strictEqual(shown(), null);
});

test('leaving the draft before the answer leaves no window over the next screen', async () => {
  const { click, answer, leave, shown } = await draft();
  await click('Ahri');
  await leave();
  await answer('Ahri');

  assert.strictEqual(shown(), null);
});

test('leaving the draft closes its window', async () => {
  const { click, answer, leave, shown } = await draft();
  await click('Ahri');
  await answer('Ahri');
  assert.strictEqual(shown(), 'Ahri');
  await leave();

  assert.strictEqual(shown(), null);
});
