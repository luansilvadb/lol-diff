// An open window of the loading screen as the data under it changes: it stays, shows the new data,
// and closes only when who it is about is gone.
import { test } from 'vitest';
import assert from 'node:assert';
import { act } from 'react';
import { AccountService } from '../../../src/features/account/index.ts';
import { ClientService } from '../../../src/features/client/index.ts';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { useLoadingDetail } from '../../../src/features/liveGame/hooks/useLoadingDetail.ts';
import { playerSubject } from '../../../src/features/liveGame/loadingDetail.ts';
import type { RosterEntry } from '../../../src/core/lcu/types.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { Store } from '../../../src/shared/lib/Store.ts';
import { ModalController } from '../../../src/shared/ui/overlays/ModalController.tsx';
import { fixture } from '../../helpers.ts';
import { renderHook } from '../../renderHook.ts';

const player = (puuid: string, championId: string, team: string) =>
  fixture<RosterEntry>({ puuid, championId, team, position: 'MIDDLE', rank: null });
const roster = [player('me', 'Ahri', 'ORDER'), player('them', 'Zed', 'CHAOS')];

async function open() {
  const registry = new ServiceRegistry();
  const modal = registry.add(ModalController, new ModalController());
  const database = new Store<{ data: { version: number } | null }>({ data: { version: 1 } });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: database }));
  const client = new Store<{ roster: RosterEntry[] | null }>({ roster });
  registry.add(ClientService, fixture<ClientService>({ store: client }));
  registry.add(AccountService, fixture<AccountService>({ store: new Store({ profile: { puuid: 'me' } }) }));
  modal.open({ title: 'details', body: null });
  const hook = await renderHook(() => useLoadingDetail(playerSubject(roster[1])), registry);
  return {
    hook, champion: () => hook.current?.player.championId, isOpen: () => !!modal.store.get().modal,
    base: (version: number | null) => act(async () => { database.set({ data: version === null ? null : { version } }); }),
    seats: (next: RosterEntry[] | null) => act(async () => { client.set({ roster: next }); }),
  };
}

test('it opens filled, and stays open with the player as they are now', async () => {
  const { hook, champion, isOpen, base, seats } = await open();
  assert.strictEqual(hook.renders[0]?.player.championId, 'Zed');
  await base(2);
  await seats([roster[0], player('them', 'Yone', 'CHAOS')]);

  assert.deepStrictEqual([champion(), isOpen()], ['Yone', true]);
});

test('it closes when who it is about is no longer there, keeping its content while it leaves', async () => {
  const { champion, isOpen, seats } = await open();
  await seats([roster[0]]);

  assert.deepStrictEqual([isOpen(), champion()], [false, 'Zed']);
});

test('it closes with the match or the database gone', async () => {
  for (const gone of ['roster', 'database']) {
    const { isOpen, seats, base } = await open();
    await (gone === 'roster' ? seats(null) : base(null));

    assert.strictEqual(isOpen(), false, gone);
  }
});
