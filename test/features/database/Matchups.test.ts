// The matchups of the champion page: only with a number, and one line when there is nothing to show.
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { test } from 'vitest';
import assert from 'node:assert';
import type { Matchup } from '../../../src/core/recommendation/generatedTypes.ts';
import { Matchups } from '../../../src/features/database/components/Matchups.tsx';
import { DatabaseService, type GameData } from '../../../src/features/database/index.ts';
import { ServiceRegistry, ServicesProvider } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture } from '../../helpers.ts';

const against = (id: string, gold: number): Matchup => ({ id, gold, measured: { matches: 1234, margin: 81.4 } });

function shown(strong: Matchup[], weak: Matchup[], lang = 'pt-BR') {
  const registry = new ServiceRegistry();
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator(lang) });
  const data = fixture<GameData>({ champ: () => null, champName: (id: string) => `${id}!` });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }) }));
  const card = createElement(Matchups, { strong, weak, onOpen: () => {} });
  return renderToStaticMarkup(createElement(ServicesProvider, { registry, children: card }));
}

test('each opponent has the gold that makes the difference, and how sure it is', () => {
  const html = shown([against('Garen', 281)], [against('Vayne', -340)]);

  assert.match(html, /Vai bem contra.*Garen!<\/span><strong class="num">\+281<.*Sofre contra.*Vayne!<\/span><strong class="num minus">−340</);
  assert.match(html, /title="1\.234 partidas, com margem de 81 de ouro/);
  assert.match(html, /Ouro aos 14 minutos/);
});

test('a side with nobody proven says so beside the other', () => {
  const html = shown([against('Garen', 281)], []);

  assert.match(html, /Garen!/);
  assert.strictEqual(html.split('Nenhum confronto passa da margem de erro.').length, 2);
});

test('without any proven matchup there is one line, in the language of the app', () => {
  assert.match(shown([], []), /^<section[^>]*><h2 class="cap">Confrontos<\/h2><p class="cp-none">Nenhum confronto passa da margem de erro\.<\/p><\/section>$/);
  assert.match(shown([], [], 'en'), /No matchup goes beyond the margin of error\./);
});
