// What the main window's services redo when another database is on screen.
import { test } from 'vitest';
import assert from 'node:assert';
import { followDatabase } from '../../src/app/followDatabase.ts';
import type { ClientService } from '../../src/features/client/index.ts';
import { DatabaseService } from '../../src/features/database/DatabaseService.ts';
import type { MatchHistoryService } from '../../src/features/matchHistory/index.ts';
import { I18nService } from '../../src/shared/i18n/I18nService.ts';
import { ModalController } from '../../src/shared/ui/overlays/ModalController.tsx';
import { TooltipController } from '../../src/shared/ui/overlays/TooltipController.ts';
import { answer, fakeSource, situation } from '../features/database/fixtures.ts';
import { fixture } from '../helpers.ts';

async function app(hasData: boolean) {
  let current = hasData ? answer('16.1.1') : null;
  const rust = fakeSource(() => current);
  const database = new DatabaseService(new I18nService(), rust.source);
  await database.load('en');
  const calls: string[] = [];
  const modal = new ModalController();
  followDatabase({
    database, modal, tooltip: new TooltipController(),
    client: fixture<ClientService>({ databaseChanged: () => calls.push('client') }),
    history: fixture<MatchHistoryService>({ refresh: async () => { calls.push('history'); } }),
  });
  const arrive = async (patch: string) => {
    current = answer(patch);
    rust.change();
    await new Promise((resolve) => setTimeout(resolve, 0));
  };
  return { calls, modal, arrive, rust };
}

test('the client and the history are read again with a new database, or with the first one', async () => {
  for (const hasData of [true, false]) {
    const { calls, arrive, rust } = await app(hasData);
    rust.tell(situation('16.1.1'));
    assert.deepStrictEqual(calls, [], 'nothing of the data changed yet');
    await arrive('16.2.1');
    assert.deepStrictEqual(calls, ['client', 'history']);
  }
});

test('a dialog written with the old database closes; one that follows it stays', async () => {
  const { modal, arrive } = await app(true);
  modal.open({ title: 'captured', body: null, captured: true });
  await arrive('16.2.1');
  assert.strictEqual(modal.store.get().modal, null);

  modal.open({ title: 'live', body: null });
  await arrive('16.3.1');
  assert.strictEqual(modal.store.get().modal?.title, 'live');
});
