import { test } from 'vitest';
import assert from 'node:assert';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { indexDatabase } from '../../src/core/data/store.ts';
import type { Champion, Item } from '../../src/core/data/types.ts';
import { checkEngine, readDatabase } from '../../scripts/lib/engineCheck.ts';
import { loadDatabase, tempDir } from '../helpers.ts';

// A small database: the four fixed enemies and one more champion, with every item.
const IDS = ['Ahri', 'Darius', 'Garen', 'Jinx', 'Leona'];
const full = loadDatabase();
const champions = full.champions.filter((c) => IDS.includes(c.id));
const database = (change: { champions?: Champion[]; items?: Item[] } = {}) => indexDatabase({
  meta: full.meta, champions, items: full.items, runes: full.runes, summoners: full.summoners, ...change,
});

function folder(items = full.items) {
  const dir = tempDir('engine-');
  const files = { meta: full.meta, champions, items, runes: full.runes, summoners: full.summoners };
  for (const [name, value] of Object.entries(files)) {
    fs.writeFileSync(path.join(dir, `${name}.json`), JSON.stringify(value));
  }
  return dir;
}

const positions = champions.reduce((sum, c) => sum + c.positions.length, 0);

test('every build and counter list of a sound database is computed without failure', () => {
  const result = checkEngine(database(), null);

  // Each position against no enemy and four of them, then each role the same way.
  assert.strictEqual(result.total, positions * 5 + 5 * 5);
  assert.deepStrictEqual(result.failures, []);
  assert.deepStrictEqual([result.compared, result.samePercent, result.changed], [0, null, []]);
});

test('the same database changes no main build', () => {
  const result = checkEngine(database(), database());

  assert.deepStrictEqual([result.compared, result.samePercent, result.changed], [positions * 5, 100, []]);
});

const withPositions = (id: string, roles: Champion['positions']) =>
  champions.map((c) => (c.id === id ? { ...c, positions: roles } : c));
const pairs = (list: Champion[]) => list.reduce((sum, c) => sum + c.positions.length, 0);

test('a position the published database had and this one lacks counts its builds as changed', () => {
  const wide = withPositions('Garen', ['TOP', 'MIDDLE']);
  for (const narrow of [withPositions('Garen', ['TOP']), withPositions('Garen', [])]) {
    const result = checkEngine(database({ champions: narrow }), database({ champions: wide }));

    assert.strictEqual(result.compared, pairs(wide) * 5);
    assert.deepStrictEqual(result.changed, ['Garen']);
    assert.ok(result.samePercent !== null && result.samePercent < 100, `${result.samePercent}`);
  }
});

test('a champion that is gone counts too, a new champion or position does not', () => {
  const narrow = withPositions('Garen', ['TOP']);
  const without = champions.filter((c) => c.id !== 'Garen');

  const gone = checkEngine(database({ champions: without }), database({ champions: narrow }));
  assert.deepStrictEqual([gone.compared, gone.changed], [pairs(narrow) * 5, ['Garen']]);

  const newChampion = checkEngine(database({ champions: narrow }), database({ champions: without }));
  assert.deepStrictEqual([newChampion.compared, newChampion.samePercent, newChampion.changed], [pairs(without) * 5, 100, []]);

  const newPosition = checkEngine(database({ champions: withPositions('Garen', ['TOP', 'MIDDLE']) }), database({ champions: narrow }));
  assert.deepStrictEqual([newPosition.compared, newPosition.samePercent, newPosition.changed], [pairs(narrow) * 5, 100, []]);
});

test('a champion whose core item is gone is listed as changed', () => {
  const jinx = checkEngine(database({ champions: champions.filter((c) => c.id === 'Jinx') }), null);
  assert.deepStrictEqual(jinx.failures, []);
  const byName = ['Infinity Edge', 'Kraken Slayer', "Yun Tal Wildarrows"];
  const without = database({ items: full.items.filter((item) => !byName.includes(item.nameEn)) });

  const result = checkEngine(without, database());

  assert.ok(result.changed.includes('Jinx'), result.changed.join());
  assert.ok(result.samePercent !== null && result.samePercent < 100);
});

test('builds naming an item the database lacks, and empty builds, are failures', () => {
  const noPotion = checkEngine(database({ items: full.items.filter((i) => i.nameEn !== 'Health Potion') }), null);
  assert.deepStrictEqual(noPotion.failures, [], 'starters are only named when they exist');

  const boots = full.items.map((i) => (i.category === 'boots' ? { ...i, into: [999999] } : i));
  const broken = checkEngine(database({ items: boots }), null);
  assert.ok(broken.failures.some((f) => f.reason === 'item 999999 is not in the database'), broken.failures[0]?.reason);

  const empty = checkEngine(database({ items: [] }), null);
  assert.ok(empty.failures.some((f) => f.champion === 'Ahri' && f.reason === 'empty build'));
});

test('a champion that breaks the engine is one failure per build, not the end of the check', () => {
  const broken = champions.map((c) => (c.id === 'Garen' ? { ...c, spells: null as unknown as Champion['spells'] } : c));

  const result = checkEngine(database({ champions: broken }), null);

  // Only Garen's builds fail, and every other computation still ran.
  const builds = result.failures.filter((f) => f.champion !== null);
  assert.ok(builds.length > 0 && builds.every((f) => f.champion === 'Garen'), JSON.stringify(builds[0]));
  assert.strictEqual(result.total, positions * 5 + 5 * 5);
});

test('a database that does not read has no champions, and says so', async () => {
  const dir = tempDir('engine-broken-');
  fs.writeFileSync(path.join(dir, 'champions.json'), '{');

  const result = checkEngine(await readDatabase(dir), null);

  assert.deepStrictEqual(result.failures.map((f) => f.reason), ['no champions']);
});

test('the script prints its result as JSON, comparing with the published folder', () => {
  const script = path.join(import.meta.dirname, '..', '..', 'scripts', 'engine-check.ts');
  const out = execFileSync(process.execPath, ['--experimental-strip-types', script, folder(), folder()], { encoding: 'utf8' });

  const result = JSON.parse(out);

  assert.deepStrictEqual([result.failures, result.samePercent], [[], 100]);
  assert.ok(result.total > 0 && result.compared > 0);
});
