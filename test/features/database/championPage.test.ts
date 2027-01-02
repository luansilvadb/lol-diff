// The champion page as the player reads it: the build of what is asked, or that there is none.
import { act, createElement } from 'react';
import { test } from 'vitest';
import assert from 'node:assert';
import type { ChampionRequest } from '../../../src/core/recommendation/generatedTypes.ts';
import { BuildService } from '../../../src/features/builds/BuildService.ts';
import { EngineService, ExportService, useChampionBuild } from '../../../src/features/builds/index.ts';
import { ClientService } from '../../../src/features/client/index.ts';
import { ChampionBody } from '../../../src/features/database/components/ChampionBody.tsx';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { MatchHistoryService } from '../../../src/features/matchHistory/index.ts';
import { SettingsService } from '../../../src/features/settings/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { Navigator } from '../../../src/shared/lib/Navigator.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { ModalController } from '../../../src/shared/ui/overlays/ModalController.tsx';
import { ToastController } from '../../../src/shared/ui/overlays/ToastController.ts';
import { TooltipController } from '../../../src/shared/ui/overlays/TooltipController.ts';
import { buildOf, data, draw, t, words } from '../../draw.ts';
import { fixture } from '../../helpers.ts';
import { renderHook } from '../../renderHook.ts';
import { answered, fakeEngine } from '../builds/fakeEngine.ts';

const champion = data.champ('Ahri')!;
const names = buildOf('Ahri').order.map((id) => data.item(id)!.name);

async function open(works: boolean) {
  const { engine, source } = fakeEngine();
  source.champion.mockImplementation(async (request) => {
    const { championId, role } = request as ChampionRequest;
    return answered({ matchups: { strong: [], weak: [] }, build: works ? buildOf(championId, role ?? undefined) : null, buildError: works ? null : 'no menu' });
  });
  const registry = new ServiceRegistry();
  const builds = registry.add(BuildService, new BuildService());
  registry.add(EngineService, engine);
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator('en') });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }), data }));
  registry.add(ClientService, fixture<ClientService>({ store: new Store({ lcu: { connected: true }, draft: null }) }));
  registry.add(MatchHistoryService, fixture<MatchHistoryService>({ store: new Store({}), learnFrom: () => [] }));
  registry.add(SettingsService, fixture<SettingsService>({ store: new Store({}) }));
  registry.add(ExportService, fixture<ExportService>({}));
  registry.add(Navigator, new Navigator());
  registry.add(ModalController, new ModalController());
  registry.add(ToastController, new ToastController());
  registry.add(TooltipController, new TooltipController());
  const page = await renderHook(() => useChampionBuild(champion.id, champion.positions), registry);
  const read = (shown = page.current) => words(draw(registry, createElement(ChampionBody, { champion, page: shown })));
  return { page, read, lane: () => act(async () => { builds.setTarget({ championId: champion.id, enemyId: null, role: 'TOP' }); }) };
}

test('the page has the build and its reasons, and another lane takes it off at once', async () => {
  const { page, read, lane } = await open(true);
  const said = read();
  assert.deepStrictEqual([...names, 'Armor against the physical damage of Zed and Darius'].filter((text) => !said.includes(text)), []);

  const before = page.renders.length;
  await lane();
  assert.deepStrictEqual(read(page.renders[before]).filter((text) => names.includes(text)), []);
  assert.ok(read().includes(names[0]));
});

test('a build that could not be worked out is a line', async () => {
  const { read } = await open(false);

  assert.strictEqual(read().filter((text) => text === t('build.failed')).length, 1);
});
