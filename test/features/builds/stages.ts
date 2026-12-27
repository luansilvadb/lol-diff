// An engine that answers in steps, as the app's does: first the table of usual builds, which is
// nobody's answer, then what was worked out, a part at a time. Each step waits for the test. What it
// answers has names of the real database, so that a screen can be drawn with it and read.
import fs from 'node:fs';
import path from 'node:path';
import { act, createElement, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { Role } from '../../../src/core/data/types.ts';
import type { Build, Kit, Progress } from '../../../src/core/recommendation/generatedTypes.ts';
import { GameData } from '../../../src/features/database/index.ts';
import { ServicesProvider, type ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { DATA_DIR, fixture, loadDatabase } from '../../helpers.ts';
import { answered, fakeEngine } from './fakeEngine.ts';

const db = loadDatabase();
const texts = JSON.parse(fs.readFileSync(path.join(DATA_DIR, 'texts', 'en.json'), 'utf8'));
export const data = new GameData(db, texts, (rel) => rel, 1, { release: 1, revision: 1 });
export const { t } = new Translator('en');

export interface Setup { items: number[]; tree: number; spells: number[]; why: string }

const LEGENDARY = db.items.filter((item) => item.category === 'legendary').map((item) => item.id);
// What the table says of everybody, and what is worked out for a question: nothing in common, so
// that one is told from the other by any name of it.
export const USUAL: Setup = { items: LEGENDARY.slice(0, 6), tree: 0, spells: [1, 21], why: 'build.why.lane' };
export const workedOut = (n: number): Setup => ({
  items: Array.from({ length: 6 }, (_, i) => LEGENDARY[6 + ((n * 6 + i) % (LEGENDARY.length - 6))]),
  tree: 1 + (n % 3), spells: [4, [14, 12, 3][n % 3]], why: 'build.why.team',
});

function runesOf(tree: number): Build['runes'] {
  const [main, other] = [db.runes.trees[tree], db.runes.trees[(tree % 3) + 1]];
  const ids = [...main.slots.map((row) => row[0].id), ...other.slots.slice(1, 3).map((row) => row[1].id), 5008, 5008, 5001];
  return { primaryStyleId: main.id, subStyleId: other.id, selectedPerkIds: ids, reasons: [] };
}

export function kitOf(championId: string, role: Role | null, setup: Setup): Kit {
  const reasons = [{ key: setup.why }];
  const item = (id: number) => ({ id, stats: [], reasons });
  const { items, spells } = setup;
  return fixture<Kit>({
    build: {
      championId, enemyId: null, role, starters: [{ id: 1056, count: 1 }], boots: null, core: items.slice(0, 3).map(item),
      later: items.slice(3, 5).map(item), situational: items.slice(5).map(item), full: items, order: items, next: null,
      runes: runesOf(setup.tree), spells: { ids: spells }, skills: { max: ['Q', 'W', 'E'], levels: [...'QWEQQRQWQWRWWEEREE'] },
    },
  });
}

export const itemNames = (setup: Setup) => setup.items.map((id) => data.item(id)!.name);
export const runeNames = (setup: Setup) => runesOf(setup.tree)!.selectedPerkIds.slice(0, 4).map((id) => data.rune(id)!.name);

type Reply = (step: Progress, request: unknown) => object;

// `reply` is what Rust answers at each step; `advance` lets every question on the way one step on.
export function stagedEngine(reply: Reply) {
  const app = fakeEngine();
  let waiting: (() => void)[] = [];
  const at = (request: unknown, step: unknown) => new Promise((go) => {
    waiting.push(() => go(answered({ ...reply(step as Progress, request), items: { progress: step, failed: false, ...(reply(step as Progress, request) as { items?: object }).items } })));
  });
  app.source.champion.mockImplementation(at);
  app.source.focus.mockImplementation(at);
  const advance = () => act(async () => { const all = waiting; waiting = []; all.forEach((go) => go()); });
  return { ...app, advance, finish: async () => { while (waiting.length) await advance(); } };
}

export const draw = (registry: ServiceRegistry, screen: ReactNode) =>
  renderToStaticMarkup(createElement(ServicesProvider, { registry, children: screen }))
    .replace(/&#x27;/g, "'").replace(/&amp;/g, '&');

// What there is to read in a frame.
export const words = (html: string) => html.split(/<[^>]+>/).map((text) => text.trim()).filter(Boolean);

// What was read in one frame and is no longer in the next: what changed before the player's eyes.
export const goneFrom = (frames: string[]) => [...new Set(frames.flatMap((frame, i) =>
  (i ? words(frames[i - 1]).filter((text) => !words(frame).includes(text)) : [])))];

export const drawn = (frames: string[], names: string[]) => names.filter((name) => frames.some((frame) => words(frame).includes(name)));
