// The champion page while its answer is worked out: what the champion usually brings and buys is
// there at once, and each part gives way to the one chosen for the match.
import { test } from 'vitest';
import assert from 'node:assert';
import { act } from 'react';
import type { Progress } from '../../../src/core/recommendation/generatedTypes.ts';
import { BuildService } from '../../../src/features/builds/BuildService.ts';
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
import { answered, fakeEngine } from './fakeEngine.ts';

const NAMES: Record<Progress, [string, number]> = { quick: ['usual', 1], runes: ['chosen', 1], items: ['chosen', 2], whole: ['chosen', 2] };

test('the runes change once they are chosen, and the items once they are', async () => {
  const { engine, source } = fakeEngine();
  const steps = { quick: deferred<void>(), runes: deferred<void>(), items: deferred<void>(), whole: deferred<void>() };
  source.champion.mockImplementation(async (_request, items) => {
    const progress = items as Progress;
    await steps[progress].promise;
    const [runes, first] = NAMES[progress];
    const build = { championId: 'Ahri', role: 'MIDDLE', runes, order: [first] };
    return answered({ matchups: { strong: [], weak: [] }, kit: { build, guide: null }, items: { progress } });
  });
  const registry = new ServiceRegistry();
  registry.add(EngineService, engine);
  registry.add(BuildService, fixture<BuildService>({ store: new Store({ target: {} }) }));
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data: {} }) }));
  registry.add(ClientService, fixture<ClientService>({ store: new Store({ lcu: { connected: true }, draft: null }) }));
  registry.add(MatchHistoryService, fixture<MatchHistoryService>({ store: new Store({}), learnFrom: () => [] }));
  registry.add(SettingsService, fixture<SettingsService>({ store: new Store({}) }));
  const page = await renderHook(() => useChampionBuild('Ahri', ['MIDDLE']), registry);
  const shown = () => page.current.build && [page.current.build.runes as unknown, page.current.build.order[0]];
  const after = async (step: Progress) => { await act(async () => { steps[step].resolve(); }); return shown(); };

  assert.strictEqual(shown(), null);
  for (const step of Object.keys(steps) as Progress[]) assert.deepStrictEqual(await after(step), NAMES[step]);
});
