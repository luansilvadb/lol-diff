// The screen shown while there is no data: what it says about the wait, and no button.
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { test } from 'vitest';
import assert from 'node:assert';
import type { DatabaseProblem } from '../../../src/core/data/types.ts';
import { DatabaseService } from '../../../src/features/database/DatabaseService.ts';
import { PreparationView } from '../../../src/features/database/views/PreparationView.tsx';
import { ServiceRegistry, ServicesProvider } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { fakeSource, situation } from './fixtures.ts';

async function screen(problem: DatabaseProblem | null) {
  const registry = new ServiceRegistry();
  const i18n = registry.add(I18nService, new I18nService());
  i18n.store.set({ translator: new Translator('pt-BR') });
  const rust = fakeSource(() => null);
  const database = registry.add(DatabaseService, new DatabaseService(i18n, rust.source));
  await database.load('pt-BR');
  rust.tell({ ...situation(''), patch: null, release: null, problem });
  return renderToStaticMarkup(createElement(ServicesProvider, { registry, children: createElement(PreparationView) }));
}

test('it says the data is being prepared and asks for nothing', async () => {
  const html = await screen(null);
  assert.match(html, /Preparando os dados do jogo/);
  assert.match(html, /O app baixa campeões e itens sozinho/);
  assert.doesNotMatch(html, /<button/);
});

test('it says when the internet is missing, and tells the other causes apart', async () => {
  assert.match(await screen({ cause: 'offline', detail: 'error sending request' }), /Parece que falta internet/);
  assert.match(await screen({ cause: 'server', detail: 'v6/index.json: HTTP 404' }), /O servidor dos dados não respondeu/);
  assert.match(await screen({ cause: 'local', detail: 'C:\\x: disk full (os error 112)' }), /O disco está cheio/);
});
