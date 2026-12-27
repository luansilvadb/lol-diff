// The screen as it is read, and the Library with and without it.
import { createElement } from 'react';
import { test } from 'vitest';
import assert from 'node:assert';
import type { Role } from '../../../src/core/data/types.ts';
import { BuildService } from '../../../src/features/builds/index.ts';
import { ChampionsView, DatabaseService, GameData, ItemsView } from '../../../src/features/database/index.ts';
import { ForceView } from '../../../src/features/force/index.ts';
import { MatchHistoryService } from '../../../src/features/matchHistory/index.ts';
import { SettingsService } from '../../../src/features/settings/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { Navigator, ViewMemory } from '../../../src/shared/lib/Navigator.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { TooltipController } from '../../../src/shared/ui/overlays/TooltipController.ts';
import { fixture, loadDatabase } from '../../helpers.ts';
import { draw, words } from '../builds/stages.ts';
import { exampleForce } from './example.ts';

const db = loadDatabase();
const NO_TEXTS = { champions: {}, items: {}, runes: {}, summoners: {} };
const TABS = { 'pt-BR': 'Sempre fortes', en: 'Always strong' };

// `proven` is null for a base without the file.
function open(view: () => React.ReactNode, proven: Role[] | null, { lang = 'pt-BR', role = null as Role | null, chosen = null as string | null } = {}) {
  const data = new GameData(db, NO_TEXTS, (rel) => rel, 1, { force: proven && exampleForce(db.champions, proven) });
  const registry = new ServiceRegistry();
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator(lang) });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }), data }));
  registry.add(Navigator, new Navigator());
  registry.add(BuildService, new BuildService());
  registry.add(TooltipController, new TooltipController());
  registry.add(MatchHistoryService, fixture<MatchHistoryService>({ store: new Store({}), learnFrom: () => [] }));
  registry.add(SettingsService, fixture<SettingsService>({ store: new Store({ settings: { pool: {} } }) }));
  const memory = registry.add(ViewMemory, new ViewMemory());
  if (role) memory.set('force.view', { role, chosen });
  return draw(registry, createElement(view));
}

const faces = (html: string) => html.split('class="force-cell"').length - 1;

test('a proven lane shows its champions in groups, with the first of the list beside them', () => {
  const html = open(ForceView, ['TOP']);
  const read = words(html);

  assert.strictEqual(faces(html), db.champions.filter((c) => c.positions.includes('TOP')).length);
  assert.strictEqual(html.split('class="force-cell" aria-pressed="true"').length, 2);
  for (const text of ['Kit roubado', 'Sempre bom', 'Na média', 'Um pouco abaixo', 'Sempre sofre', 'No pior momento', 'Vai bem contra', 'Lutas simuladas']) assert.ok(read.includes(text), text);
  assert.ok(read.includes('Calculado pelo motor em 4.200.000 lutas simuladas, patch 16.24'));
  assert.ok(read.some((text) => /^Kit roubado, 1º de \d+ do topo$/.test(text)));
});

test('the panel is about the champion chosen, in the language of the app', () => {
  const read = words(open(ForceView, ['TOP', 'SUPPORT'], { lang: 'en', role: 'SUPPORT', chosen: 'Thresh' }));

  assert.ok(read.includes('Thresh'));
  assert.ok(read.some((text) => /, #\d+ of \d+ as support$/.test(text)));
  assert.ok(read.includes('Worked out by the engine in 4,200,000 simulated fights, patch 16.24'));
});

test('a lane still to be proven shows one line and no champion at all', () => {
  const html = open(ForceView, ['TOP'], { role: 'JUNGLE' });

  assert.strictEqual(faces(html), 0);
  assert.ok(!html.includes('<img') && !html.includes('<aside'));
  assert.ok(words(html).includes('O motor ainda está aprendendo esta rota.'));
  assert.ok(words(open(ForceView, ['TOP'], { role: 'JUNGLE', lang: 'en' })).includes('The engine is still learning this lane.'));
});

test('the Library offers the list only while a lane is proven, and is otherwise the same', () => {
  for (const [name, view] of [['champions', ChampionsView], ['items', ItemsView]] as const) for (const lang of ['pt-BR', 'en'] as const) {
    const plain = open(view, null, { lang });
    assert.ok(open(view, ['MIDDLE'], { lang }).includes(TABS[lang]), `${name} ${lang}`);
    assert.ok(!plain.includes(TABS[lang]), `${name} ${lang}`);
    assert.strictEqual(open(view, [], { lang }), plain, `${name} ${lang}`);
  }
});

test('the list left open gives way to the champions when a newer base has none', () => {
  for (const proven of [null, []]) assert.strictEqual(open(ForceView, proven), open(ChampionsView, proven));
});
