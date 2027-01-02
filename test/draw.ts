// Screens drawn as HTML with the real database and its English texts, and a build to draw (needs
// `npm run fetch-data`).
import fs from 'node:fs';
import path from 'node:path';
import { createElement, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { Role } from '../src/core/data/types.ts';
import type { Build } from '../src/core/recommendation/generatedTypes.ts';
import { GameData } from '../src/features/database/index.ts';
import { ServicesProvider, type ServiceRegistry } from '../src/shared/hooks/services.tsx';
import { Translator } from '../src/shared/i18n/Translator.ts';
import { DATA_DIR, loadDatabase } from './helpers.ts';

const db = loadDatabase();
const texts = JSON.parse(fs.readFileSync(path.join(DATA_DIR, 'texts', 'en.json'), 'utf8'));
export const data = new GameData(db, texts, (rel) => rel, 1, { release: 1, revision: 1 });
export const { t } = new Translator('en');

const items = db.items.filter((item) => item.category === 'legendary').slice(0, 6).map((item) => item.id);
const [main, sub] = db.runes.trees;
const runes = [...main.slots.map((row) => row[0].id), ...sub.slots.slice(1, 3).map((row) => row[1].id), 5008, 5008, 5001];
const item = (id: number) => ({ id, stats: [], reasons: [{ key: 'why.armor', params: { champs: 'Zed,Darius' } }] });

export const buildOf = (championId: string, role?: Role): Build => ({
  championId, enemyId: null, role, starters: [{ id: 1056, count: 1 }], boots: null, core: items.slice(0, 3).map(item),
  later: items.slice(3, 5).map(item), situational: items.slice(5).map(item), full: items, order: items, next: null,
  runes: { primaryStyleId: main.id, subStyleId: sub.id, selectedPerkIds: runes }, spells: { ids: [4, 14] },
  skills: { max: ['Q', 'W', 'E'], levels: [...'QWEQQRQWQWRWWEEREE'] },
});

export const draw = (registry: ServiceRegistry, screen: ReactNode) =>
  renderToStaticMarkup(createElement(ServicesProvider, { registry, children: screen }))
    .replace(/&#x27;/g, "'").replace(/&amp;/g, '&');

// What there is to read on a screen, in order.
export const words = (html: string) => html.split(/<[^>]+>/).map((text) => text.trim()).filter(Boolean);
