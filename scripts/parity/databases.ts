// Temporary. The databases the cases run on: the real ones, a slim copy for the crate's tests
// and damaged copies with the holes, gaps and loops a base could have.
import fs from 'node:fs';
import path from 'node:path';
import { indexDatabase } from '../../src/core/data/store.ts';
import type { Db, RawDatabase } from '../../src/core/data/types.ts';
import type { Random } from './random.ts';

const FILES = ['meta', 'champions', 'items', 'runes', 'summoners'] as const;

export function readRaw(dir: string): RawDatabase {
  const read = (name: string) => JSON.parse(fs.readFileSync(path.join(dir, `${name}.json`), 'utf8'));
  return Object.fromEntries(FILES.map((name) => [name, read(name)])) as unknown as RawDatabase;
}

export function writeRaw(dir: string, raw: RawDatabase) {
  fs.mkdirSync(dir, { recursive: true });
  for (const name of FILES) fs.writeFileSync(path.join(dir, `${name}.json`), JSON.stringify(raw[name]));
}

// The database as the engine sees it after writing and reading it back.
export function save(dir: string, raw: RawDatabase): Db {
  writeRaw(dir, raw);
  return indexDatabase(readRaw(dir));
}

// Only what the engine reads, so the copy in the repository stays small.
export function slim(raw: RawDatabase): RawDatabase {
  const champions = raw.champions.map((c) => ({
    ...c, info: {}, passiveIcon: '', icon: '',
    spells: c.spells.map((s) => ({ ...s, cooldown: '', cost: '', range: '', icon: '' })),
  }));
  const items = raw.items.map(({ id, nameEn, gold, tags, from, into, category, features }) =>
    ({ id, nameEn, gold, tags: tags.slice(0, 0), from, into, category, features, icon: '' }));
  const runes = {
    trees: raw.runes.trees.map((t) => ({ ...t, icon: '', slots: t.slots.map((row) => row.map((r) => ({ ...r, icon: '' }))) })),
    shards: raw.runes.shards.map((s) => ({ ...s, icon: '' })),
  };
  return { meta: raw.meta, champions, items, runes, summoners: raw.summoners.map((s) => ({ ...s, icon: '' })) };
}

const drop = <T extends object>(rng: Random, map: T, p: number): T =>
  Object.fromEntries(Object.entries(map).filter(() => !rng.chance(p))) as T;

export function holes(rng: Random, raw: RawDatabase): RawDatabase {
  const champions = raw.champions.map((c) => {
    const out = {
      ...c,
      ratings: drop(rng, c.ratings, 0.15), traits: drop(rng, c.traits, 0.15), stats: drop(rng, c.stats, 0.15),
      positions: rng.chance(0.12) ? [] : c.positions, tags: rng.chance(0.1) ? [] : c.tags,
      archetypes: rng.chance(0.1) ? [] : c.archetypes,
      positionRates: rng.chance(0.3) || !c.positionRates ? null : drop(rng, c.positionRates, 0.3),
      spells: rng.chance(0.1) ? c.spells.slice(0, rng.int(4)) : c.spells.map((s) => (rng.chance(0.15) ? { ...s, labels: [] } : s)),
    };
    if (rng.chance(0.5)) delete out.scaling;
    return out;
  });
  const items = raw.items.map((i) => {
    const features = { ...i.features, stats: drop(rng, i.features.stats, 0.15), flags: drop(rng, i.features.flags, 0.2) };
    if (rng.chance(0.5)) delete features.values;
    else if (features.values) features.values = drop(rng, features.values, 0.3);
    return {
      ...i, features, gold: drop(rng, i.gold, 0.03),
      from: rng.chance(0.08) ? [] : i.from, into: rng.chance(0.1) ? [] : i.into,
    };
  });
  return { ...raw, champions, items };
}

// No boots, potion or support items, no summoner spells, no meta.
export function bare(raw: RawDatabase): RawDatabase {
  const gone = ['boots', 'boots-upgrade', 'support', 'consumable', 'starter'];
  return { ...raw, meta: null, items: raw.items.filter((i) => !gone.includes(i.category)), summoners: [] };
}

export function brokenRunes(raw: RawDatabase): [string, RawDatabase][] {
  const { trees, shards } = raw.runes;
  const variants: [string, typeof trees][] = [
    ['runes-empty-row', trees.map((t, i) => ({ ...t, slots: t.slots.map((row, j) => (j === 1 + (i % 3) ? [] : row)) }))],
    ['runes-one-tree', trees.slice(0, 1)],
    ['runes-none', []],
    ['runes-no-rows', trees.map((t) => ({ ...t, slots: [] }))],
    ['runes-short', trees.map((t, i) => ({ ...t, slots: i % 2 ? t.slots.slice(0, 2) : t.slots }))],
    ['runes-renamed', trees.map((t) => ({ ...t, slots: t.slots.map((row) => row.map((r) => ({ ...r, nameEn: `${r.nameEn}?` }))) }))],
  ];
  return variants.map(([name, list]) => [name, { ...raw, runes: { trees: list, shards } }]);
}

// Recipes that contain themselves, directly or through a part.
export function cycles(rng: Random, raw: RawDatabase): RawDatabase {
  // Copies: the loops must not reach the database the other variants are made from.
  const items = raw.items.map((i) => ({ ...i, from: i.from.length && rng.chance(0.12) ? [...i.from, i.id] : i.from }));
  const byId = new Map(items.map((i) => [i.id, i]));
  for (const i of items) {
    const part = byId.get(i.from[0]);
    if (part && rng.chance(0.05)) part.from = [i.id];
  }
  return { ...raw, items };
}
