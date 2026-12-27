// What the main window's services redo when another database is on screen.
import { test } from 'vitest';
import assert from 'node:assert';
import { followDatabase } from '../../src/app/followDatabase.ts';
import type { ClientService } from '../../src/features/client/index.ts';
import { DatabaseService } from '../../src/features/database/DatabaseService.ts';
import type { MatchHistoryService } from '../../src/features/matchHistory/index.ts';
import { I18nService } from '../../src/shared/i18n/I18nService.ts';
import { TooltipController } from '../../src/shared/ui/overlays/TooltipController.ts';
import { answer, fakeSource, situation } from '../features/database/fixtures.ts';
import { fixture } from '../helpers.ts';

async function app(hasData: boolean) {
  let current = hasData ? answer('16.1.1') : null;
  const rust = fakeSource(() => current);
  const database = new DatabaseService(new I18nService(), rust.source);
  await database.load('en');
  const calls: string[] = [];
  const tooltip = new TooltipController();
  followDatabase({
    database, tooltip,
    client: fixture<ClientService>({ databaseChanged: () => calls.push('client') }),
    history: fixture<MatchHistoryService>({ refresh: async () => { calls.push('history'); } }),
  });
  const arrive = async (patch: string) => {
    current = answer(patch);
    rust.change();
    await new Promise((resolve) => setTimeout(resolve, 0));
  };
  return { calls, tooltip, arrive, rust };
}

test('the client and the history are read again with a new database, or with the first one', async () => {
  for (const hasData of [true, false]) {
    const { calls, arrive, rust } = await app(hasData);
    rust.tell(situation('no network', true));
    assert.deepStrictEqual(calls, [], 'nothing of the data changed yet');
    await arrive('16.2.1');
    assert.deepStrictEqual(calls, ['client', 'history']);
  }
});

test('a tooltip, written with the old database, does not outlive it', async () => {
  const { tooltip, arrive } = await app(true);
  tooltip.show('of the old database', 0, 0);
  await arrive('16.2.1');

  assert.strictEqual(tooltip.store.get().content, null);
});
