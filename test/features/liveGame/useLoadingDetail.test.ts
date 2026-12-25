// An open window of the loading screen as the data under it changes: it stays, shows the new data,
// and closes only when what it is about is gone.
import { test } from 'vitest';
import assert from 'node:assert';
import { act } from 'react';
import { AccountService } from '../../../src/features/account/index.ts';
import { Answers } from '../../../src/features/builds/Answers.ts';
import { EngineService } from '../../../src/features/builds/index.ts';
import { ClientService } from '../../../src/features/client/index.ts';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { useLoadingDetail } from '../../../src/features/liveGame/hooks/useLoadingDetail.ts';
import { useLoadingMatch } from '../../../src/features/liveGame/hooks/useLoadingMatch.ts';
import { playerSubject, type Detail } from '../../../src/features/liveGame/loadingDetail.ts';
import type { RosterEntry } from '../../../src/core/lcu/types.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { Store } from '../../../src/shared/lib/Store.ts';
import { ModalController } from '../../../src/shared/ui/overlays/ModalController.tsx';
import { fixture } from '../../helpers.ts';
import { deferred, renderHook } from '../../renderHook.ts';

const player = (puuid: string, championId: string, team: string) =>
  fixture<RosterEntry>({ puuid, championId, team, position: 'MIDDLE', rank: null });
const roster = [player('me', 'Ahri', 'ORDER'), player('them', 'Zed', 'CHAOS')];

// The loading screen's services; `sync` is a history that arrives, which every question's key counts.
function services() {
  const registry = new ServiceRegistry();
  const modal = registry.add(ModalController, new ModalController());
  const database = new Store<{ data: { version: number } | null }>({ data: { version: 1 } });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: database }));
  const client = new Store<{ roster: RosterEntry[] | null }>({ roster });
  registry.add(ClientService, fixture<ClientService>({ store: client }));
  registry.add(AccountService, fixture<AccountService>({ store: new Store({ profile: { puuid: 'me' } }) }));
  const pending: ReturnType<typeof deferred<unknown>>[] = [];
  let history = 0;
  registry.add(EngineService, fixture<EngineService>({
    views: new Answers(), depends: () => `${database.get().data?.version}.${history}`,
    loading: () => { pending.push(deferred<unknown>()); return pending[pending.length - 1].promise; },
  }));
  const answer = (brief: string) => act(async () => {
    pending[pending.length - 1].resolve({ notes: { briefs: { Zed: brief }, composition: {}, allyTips: [] }, keystone: null, opponent: 0 });
  });
  return { registry, modal, database, client, answer, sync: () => { history += 1; } };
}

const briefOf = (detail: Detail | null) => (detail as Extract<Detail, { kind: 'player' }> | null)?.brief;

async function open() {
  const { registry, modal, database, client, answer } = services();
  modal.open({ title: 'details', body: null });
  const hook = await renderHook(() => useLoadingDetail(playerSubject(roster[1])), registry);
  const brief = () => briefOf(hook.current);
  return {
    hook, answer, brief,
    isOpen: () => !!modal.store.get().modal,
    base: (version: number | null) => act(async () => { database.set({ data: version === null ? null : { version } }); }),
    seats: (next: RosterEntry[] | null) => act(async () => { client.set({ roster: next }); }),
  };
}

test('it opens filled with what the screen shows, before its own question is answered', async () => {
  const { registry, answer, sync } = services();
  await renderHook(() => useLoadingMatch(roster, 'me'), registry);
  await answer('on screen');
  // Nothing redraws the screen behind for a history, so its answer is to another question.
  sync();
  const opened = await renderHook(() => useLoadingDetail(playerSubject(roster[1])), registry);
  assert.strictEqual(briefOf(opened.renders[0]), 'on screen');
  await answer('after the history');

  assert.strictEqual(briefOf(opened.current), 'after the history');
});

test('with a new base the window stays open, with what it showed until the new answer', async () => {
  const { answer, brief, isOpen, base } = await open();
  // Waiting for the engine is not the subject being gone.
  assert.ok(isOpen());
  await answer('of the old base');
  assert.strictEqual(brief(), 'of the old base');
  await base(2);
  assert.deepStrictEqual([brief(), isOpen()], ['of the old base', true]);
  await answer('of the new base');

  assert.deepStrictEqual([brief(), isOpen()], ['of the new base', true]);
});

test('it closes when who it is about is no longer there, keeping its content while it leaves', async () => {
  const { answer, brief, isOpen, seats } = await open();
  await answer('brief');
  await seats([roster[0]]);
  await answer('brief');

  assert.deepStrictEqual([isOpen(), brief()], [false, 'brief']);
});

test('it closes with the match or the database gone', async () => {
  for (const gone of ['roster', 'database']) {
    const { answer, isOpen, seats, base } = await open();
    await answer('brief');
    await (gone === 'roster' ? seats(null) : base(null));

    assert.strictEqual(isOpen(), false, gone);
  }
});
