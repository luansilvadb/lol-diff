// The champion page drawn at every step of the engine: what the player reads, and when.
import { act, createElement } from 'react';
import { test } from 'vitest';
import assert from 'node:assert';
import type { ItemQuestion } from '../../../src/core/recommendation/generatedTypes.ts';
import { BuildService } from '../../../src/features/builds/BuildService.ts';
import { ExportService } from '../../../src/features/builds/ExportService.ts';
import { BuildActions, EngineService, useChampionBuild } from '../../../src/features/builds/index.ts';
import { ReportService } from '../../../src/features/builds/ReportService.ts';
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
import { fixture } from '../../helpers.ts';
import { renderHook } from '../../renderHook.ts';
import { data, draw, drawn, goneFrom, itemNames, kitOf, runeNames, stagedEngine, t, USUAL, words, workedOut } from '../builds/stages.ts';

interface Asked { championId: string; enemyId: string | null; role: 'MIDDLE' | null }

// Every question has a build of its own, by who is against it; `lost` ones the engine fails at.
function open(lost: (asked: Asked) => boolean = () => false) {
  const number = ({ championId, enemyId }: Asked) => data.champions.findIndex((c) => c.id === (enemyId ?? championId));
  const engine = stagedEngine((step, request) => {
    const asked = request as Asked;
    const failed = lost(asked) && step !== 'quick';
    const setup = step === 'quick' || failed ? USUAL : workedOut(number(asked));
    return {
      matchups: { strong: [], weak: [] }, kitError: null, kit: kitOf(asked.championId, asked.role, setup),
      items: failed ? { progress: 'whole', failed: true } : { question: fixture<ItemQuestion>({}) },
    };
  });
  const registry = new ServiceRegistry();
  const builds = registry.add(BuildService, new BuildService());
  registry.add(EngineService, engine.engine);
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator('en') });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }), data }));
  registry.add(ClientService, fixture<ClientService>({ store: new Store({ lcu: { connected: true }, draft: null }) }));
  registry.add(MatchHistoryService, fixture<MatchHistoryService>({ store: new Store({}), learnFrom: () => [] }));
  registry.add(SettingsService, fixture<SettingsService>({ store: new Store({}) }));
  for (const [service, fake] of [[Navigator, new Navigator()], [ModalController, new ModalController()], [ToastController, new ToastController()], [TooltipController, new TooltipController()], [ExportService, {}], [ReportService, {}]] as const)
    registry.add(service as typeof Navigator, fake as Navigator);

  // Each frame is the page as the player sees it: the buttons and the blocks of the build.
  async function visit(championId: string) {
    const champion = data.champ(championId)!;
    const page = await renderHook(() => useChampionBuild(championId, champion.positions), registry);
    const frames = (from = 0) => page.renders.slice(from).filter((shown) => shown.answered).map((shown) => draw(registry, [
      createElement(BuildActions, { key: 'actions', ...shown }), createElement(ChampionBody, { key: 'body', champion, page: shown }),
    ]));
    return { frames, page, setup: (enemyId: string | null = null) => workedOut(number({ championId, enemyId, role: null })) };
  }
  const against = (championId: string, target: object) => act(async () => { builds.setTarget({ championId, enemyId: null, role: null, ...target }); });
  return { ...engine, visit, against };
}

const waiting = (html: string) => /class="ghost|aria-busy="true"/.test(html);
const names = (setup: typeof USUAL) => [...itemNames(setup), ...runeNames(setup)];

// Five at a time: a whole page is drawn at every step of each.
for (const from of [0, 5, 10, 15]) {
  const five = data.champions.slice(from, from + 5).map(({ id }) => id);
  test(`rule 1: twenty champions opened (${five.join(', ')}): each block of the page appears once, final, and nothing usual is ever drawn`, async () => {
    const { visit, finish } = open();
    for (const id of five) {
      const { frames, setup } = await visit(id);
      await finish();
      const all = frames();

      assert.deepStrictEqual(drawn(all, names(USUAL)), [], `${id}: usual`);
      // Of all that was ever read on the page, only the line of the search went away.
      assert.deepStrictEqual(goneFrom(all), [t('build.searching')], `${id}: changed`);
      assert.ok(waiting(all[0]) && !waiting(all[all.length - 1]), id);
      assert.deepStrictEqual(drawn(all.slice(-1), names(setup())), names(setup()), `${id}: missing`);
    }
  });
}

test('rule 1: the page can be applied only once its part is final', async () => {
  const { visit, advance } = open();
  const { frames } = await visit('Ahri');
  const enabled = () => ['build.export', 'build.applyRunes'].map((key) => {
    const button = frames().slice(-1)[0].split('<button').find((part) => part.includes(t(key)))!;
    return !button.slice(0, button.indexOf('>')).includes('disabled');
  });
  const seen: boolean[][] = [];
  for (let step = 0; step < 3; step += 1) { await advance(); seen.push(enabled()); }

  assert.deepStrictEqual(seen, [[false, false], [false, true], [true, true]]);
});

test('rule 2: another opponent keeps the whole build on screen, says it is looking again, and then changes all of it at once', async () => {
  const { visit, against, advance, finish } = open();
  const { frames, page, setup } = await visit('Ahri');
  await finish();
  const [before, start] = [frames().slice(-1)[0], page.renders.length];
  await against('Ahri', { enemyId: 'Zed' });
  for (let step = 0; step < 3; step += 1) await advance();

  for (const frame of frames(start)) {
    assert.deepStrictEqual(drawn([frame], names(setup('Zed'))), []);
    assert.deepStrictEqual(words(before).filter((text) => !words(frame).includes(text)), []);
    assert.ok(words(frame).includes(t('build.searchingAgain')));
  }
  await finish();
  const after = frames().slice(-1);
  assert.deepStrictEqual(drawn(after, names(setup('Zed'))), names(setup('Zed')));
  assert.deepStrictEqual(drawn(after, itemNames(setup())), []);
  assert.ok(!words(after[0]).includes(t('build.searchingAgain')));
});

test('rule 2: another lane takes the build off the screen at once', async () => {
  const { visit, against, finish } = open();
  const { frames, page, setup } = await visit('Ahri');
  await finish();
  const start = page.renders.length;
  await against('Ahri', { role: 'TOP' });

  assert.deepStrictEqual(drawn(frames(start), names(setup())), []);
  assert.ok(frames(start).every((frame) => words(frame).includes(t('build.searching'))));
});

test('rule 3: a build that could not be worked out is a line, not the usual build', async () => {
  const { visit, finish } = open(() => true);
  const { frames } = await visit('Ahri');
  await finish();
  const last = frames().slice(-1)[0];

  assert.deepStrictEqual(drawn(frames(), names(USUAL)), []);
  assert.strictEqual(words(last).filter((text) => text === t('build.failed')).length, 1);
  assert.ok(!waiting(last));
});
