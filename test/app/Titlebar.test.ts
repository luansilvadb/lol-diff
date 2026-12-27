// The title bar's patch and the mark beside it: its text, what it means in both languages and when
// it is not there.
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { afterAll, beforeAll, test, vi } from 'vitest';
import assert from 'node:assert';
import { Titlebar } from '../../src/app/Titlebar.tsx';
import { AccountService } from '../../src/features/account/index.ts';
import { ClientService } from '../../src/features/client/index.ts';
import { DatabaseService } from '../../src/features/database/index.ts';
import { LiveGameService } from '../../src/features/liveGame/index.ts';
import { ServiceRegistry, ServicesProvider } from '../../src/shared/hooks/services.tsx';
import { I18nService } from '../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../src/shared/i18n/Translator.ts';
import { Store } from '../../src/shared/lib/Store.ts';
import { TooltipController } from '../../src/shared/ui/overlays/TooltipController.ts';
import { answer, fakeSource, situation } from '../features/database/fixtures.ts';
import { fixture } from '../helpers.ts';

// The window buttons ask for the pixel ratio of the screen.
beforeAll(() => vi.stubGlobal('window', { devicePixelRatio: 1 }));
afterAll(() => vi.unstubAllGlobals());

async function bar(lang: string, fetchFailing: boolean, hasData = true) {
  const registry = new ServiceRegistry();
  const i18n = registry.add(I18nService, new I18nService());
  registry.add(TooltipController, new TooltipController());
  const client = { lcu: { connected: false }, phase: '', mode: null, draft: null };
  registry.add(ClientService, fixture<ClientService>({ store: new Store(client) }));
  registry.add(LiveGameService, fixture<LiveGameService>({ store: new Store({ demo: false }) }));
  registry.add(AccountService, fixture<AccountService>({ store: new Store({ profile: null }) }));
  const rust = fakeSource(() => (hasData ? answer('16.24.1') : null));
  const database = registry.add(DatabaseService, new DatabaseService(i18n, rust.source));
  await database.load(lang);
  i18n.store.set({ translator: new Translator(lang) });
  rust.tell(situation('HTTP 500', fetchFailing));
  return renderToStaticMarkup(createElement(ServicesProvider, { registry, children: createElement(Titlebar) }));
}

const TEXTS = [
  ['pt-BR', 'sem conexão com os dados', 'Não foi possível buscar os dados novos. O app segue com os do patch 26.24 e tenta de novo sozinho.'],
  ['en', 'no connection to the data', 'The new data could not be fetched. The app carries on with the data of patch 26.24 and tries again by itself.'],
];

test('the patch is the one the player knows, with no mark while the data can be fetched', async () => {
  const html = await bar('pt-BR', false);
  assert.ok(html.includes('id="patch">Patch 26.24</span><span class="title-status" id="profile"'), html);
});

test('a failing fetch is said beside the patch, to the eye on hover and to screen readers', async () => {
  for (const [lang, mark, why] of TEXTS) {
    const html = await bar(lang, true);
    assert.ok(html.includes(`id="patch">Patch 26.24</span><span class="title-status title-fetch-failing" id="fetch-failing">${mark}<span class="sr-only">: ${why}</span>`), html);
  }
});

test('with no data there is neither a patch nor a mark', async () => {
  const html = await bar('pt-BR', true, false);
  assert.ok(html.includes('id="patch"></span><span class="title-status" id="profile"'), html);
});
