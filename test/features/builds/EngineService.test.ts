// What the screens ask of the engine: never an answer of another database.
import { test } from 'vitest';
import assert from 'node:assert';
import { StaleBase } from '../../../src/features/builds/StaleBase.ts';
import { answered, fakeEngine } from './fakeEngine.ts';

const request = { team: {} };

test('an answer of another database is refused, and the one of the database on screen is not', async () => {
  const { engine, source, data } = fakeEngine();
  source.loading.mockResolvedValueOnce(answered('newer release', 2, 1));
  await assert.rejects(engine.loading(request), StaleBase);
  source.loading.mockResolvedValueOnce(answered('repaired', 1, 2));
  await assert.rejects(engine.loading(request), StaleBase);

  const before = engine.depends();
  Object.assign(data, { version: 2, release: 2 });
  source.loading.mockResolvedValueOnce(answered('of release 2', 2, 1));
  assert.strictEqual(await engine.loading(request), 'of release 2');
  assert.notStrictEqual(engine.depends(), before);
});
