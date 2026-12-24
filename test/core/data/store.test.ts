// Reading a database folder, as the engine check of the robot does.
import { test } from 'vitest';
import assert from 'node:assert';
import { loadDatabase } from '../../../src/core/data/store.ts';

test('a database loads with lookup tables and survives missing or broken files', async () => {
  const files: Record<string, string> = {
    'meta.json': 'not json',
    'champions.json': JSON.stringify([{ id: 'Ahri', key: 103 }]),
    'items.json': JSON.stringify([{ id: 1001, nameEn: 'Boots' }]),
  };
  const db = await loadDatabase(async (name) => files[name] ?? null);
  assert.strictEqual(db.byKey[103].id, 'Ahri');
  assert.strictEqual(db.itemById[1001].nameEn, 'Boots');
  assert.deepStrictEqual([db.meta, db.runes.trees, db.summoners], [null, [], []]);
});
