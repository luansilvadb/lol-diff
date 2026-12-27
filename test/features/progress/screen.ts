// Draws a part of the Progress tab over a small base with the readings the test gives it.
import { createElement, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { indexDatabase } from '../../../src/core/data/store.ts';
import type { Champion, ProgressReading } from '../../../src/core/data/types.ts';
import { DatabaseService, GameData } from '../../../src/features/database/index.ts';
import type { Filter } from '../../../src/features/progress/standings.ts';
import { ServiceRegistry, ServicesProvider } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { ViewMemory } from '../../../src/shared/lib/Navigator.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture } from '../../helpers.ts';
import { CHAMPIONS } from './readings.ts';

// `readings` null is a base from before there were any.
export function base(readings: ProgressReading[] | null): GameData {
  const champions = CHAMPIONS.map(({ id, positions }) => fixture<Champion>({ id, positions, spells: [], icon: `${id}.png` }));
  const db = indexDatabase({ meta: null, champions, items: [], runes: { trees: [], shards: [] }, summoners: [] });
  const names = Object.fromEntries(CHAMPIONS.map(({ id, name }) => [id, { name, spells: [] }]));
  const texts = fixture<ConstructorParameters<typeof GameData>[1]>({ champions: names, items: {}, runes: {}, summoners: {} });
  return new GameData(db, texts, (rel) => rel, 1, readings ? { progress: { readings } } : {});
}

interface Options { lang?: string; filter?: Filter }

export function draw(data: GameData | null, screen: ReactNode, { lang = 'pt-BR', filter }: Options = {}): string {
  const registry = new ServiceRegistry();
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator(lang) });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }) }));
  const memory = registry.add(ViewMemory, new ViewMemory());
  if (filter) memory.set('progress.filter', filter);
  return renderToStaticMarkup(createElement(ServicesProvider, { registry, children: screen }));
}

export const words = (html: string) => html.replace(/<[^>]*>/g, ' ').replace(/&#x27;/g, "'").replace(/\s+/g, ' ').trim();
