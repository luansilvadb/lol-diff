// The mark next to the patch: its text, the reason in both languages and when it is not there.
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { test } from 'vitest';
import assert from 'node:assert';
import { OutdatedMark } from '../../src/app/OutdatedMark.tsx';
import type { Outdated } from '../../src/core/data/types.ts';
import { DatabaseService } from '../../src/features/database/DatabaseService.ts';
import { ServiceRegistry, ServicesProvider } from '../../src/shared/hooks/services.tsx';
import { I18nService } from '../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../src/shared/i18n/Translator.ts';
import { TooltipController } from '../../src/shared/ui/overlays/TooltipController.ts';
import { answer, fakeSource, situation } from '../features/database/fixtures.ts';

async function mark(lang: string, outdated: Outdated | null, hasData = true) {
  const registry = new ServiceRegistry();
  const i18n = registry.add(I18nService, new I18nService());
  registry.add(TooltipController, new TooltipController());
  const rust = fakeSource(() => (hasData ? answer('16.1.1') : null));
  const database = registry.add(DatabaseService, new DatabaseService(i18n, rust.source));
  await database.load(lang);
  i18n.store.set({ translator: new Translator(lang) });
  rust.tell({ ...situation('16.1.1'), outdated });
  return renderToStaticMarkup(createElement(ServicesProvider, { registry, children: createElement(OutdatedMark) }));
}

const REASONS: [Outdated, string, string][] = [
  [{ code: 'download', patch: '16.2.1', error: 'HTTP 500' }, 'Há dados do patch 16.2.1 e não foi possível baixar. O app tenta de novo sozinho.',
    'There is data for patch 16.2.1 and it could not be downloaded. The app tries again by itself.'],
  [{ code: 'held', patch: '16.2.1' }, 'Os dados novos do patch 16.2.1 estão em verificação e chegam sozinhos.',
    'The new data of patch 16.2.1 is being checked and arrives by itself.'],
  [{ code: 'stale' }, 'A verificação dos dados está parada há mais de 3 dias. O app segue com a última base.',
    'Data checks have been stopped for more than 3 days. The app keeps the latest database.'],
];

test('it says outdated and why, to the eye on hover and to screen readers', async () => {
  for (const [outdated, pt, en] of REASONS) {
    assert.match(await mark('pt-BR', outdated), new RegExp(`id="outdated">desatualizado<span class="sr-only">: ${pt.replace(/\./g, '\\.')}</span>`));
    assert.ok((await mark('en', outdated)).includes(`outdated<span class="sr-only">: ${en}</span>`), outdated.code);
  }
});

test('up to date data, or no data at all, has no mark', async () => {
  assert.strictEqual(await mark('pt-BR', null), '');
  assert.strictEqual(await mark('pt-BR', { code: 'stale' }, false), '');
});
