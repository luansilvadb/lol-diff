// The champion page with a client slow with its rune pages: the build does not wait for them.
import { afterEach, beforeEach, test, vi } from 'vitest';
import assert from 'node:assert';
import { act } from 'react';
import { BuildService } from '../../../src/features/builds/BuildService.ts';
import { PATIENCE } from '../../../src/features/builds/EngineService.ts';
import { EngineService } from '../../../src/features/builds/index.ts';
import { useChampionBuild } from '../../../src/features/builds/hooks/useChampionBuild.ts';
import { ClientService } from '../../../src/features/client/index.ts';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { MatchHistoryService } from '../../../src/features/matchHistory/index.ts';
import { SettingsService } from '../../../src/features/settings/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture } from '../../helpers.ts';
import { deferred, renderHook } from '../../renderHook.ts';
import { answered, CLIENT_PAGE, fakeEngine, WANTED, WHOLE } from './fakeEngine.ts';

beforeEach(() => { vi.useFakeTimers(); });
afterEach(() => { vi.useRealTimers(); });

test('the build appears with its own runes, then has the client\'s', async () => {
  const { engine, source, client } = fakeEngine();
  client.connected = true;
  const pages = deferred<unknown>();
  client.lcu.get.mockReturnValue(pages.promise);
  source.champion.mockImplementation(async (request) => {
    const read = !!(request as { pages: { MIDDLE?: unknown } }).pages?.MIDDLE;
    const build = { championId: 'Ahri', runes: read ? 'client page' : 'own' };
    return answered({ matchups: { strong: [], weak: [] }, kit: { build, guide: null }, items: WHOLE, wantedPages: read ? null : WANTED });
  });
  const registry = new ServiceRegistry();
  registry.add(EngineService, engine);
  registry.add(BuildService, fixture<BuildService>({ store: new Store({ target: {} }) }));
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data: {} }) }));
  registry.add(ClientService, fixture<ClientService>({ store: new Store({ lcu: { connected: true }, draft: null }) }));
  registry.add(MatchHistoryService, fixture<MatchHistoryService>({ store: new Store({}), learnFrom: () => [] }));
  registry.add(SettingsService, fixture<SettingsService>({ store: new Store({}) }));
  const page = await renderHook(() => useChampionBuild('Ahri', ['MIDDLE']), registry);
  const runes = () => (page.current.build as unknown as { runes: string } | null)?.runes;

  await act(async () => { await vi.advanceTimersByTimeAsync(PATIENCE); });
  assert.strictEqual(runes(), 'own');
  await act(async () => { pages.resolve([CLIENT_PAGE]); });
  assert.strictEqual(runes(), 'client page');
});
