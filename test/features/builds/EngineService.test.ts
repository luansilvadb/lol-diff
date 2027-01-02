// What the screens ask of the engine: never an answer of another database, and the saved matches
// only where they count.
import { test } from 'vitest';
import assert from 'node:assert';
import type { DraftInput } from '../../../src/features/builds/EngineService.ts';
import { StaleBase } from '../../../src/features/builds/StaleBase.ts';
import { answered, fakeEngine } from './fakeEngine.ts';

const request = { team: {} };
const draft: DraftInput = { live: false, allies: [], enemies: [], bans: [], myRole: 'MIDDLE', marked: null };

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

test('other saved matches are uploaded again and make another question', async () => {
  const { engine, source, record } = fakeEngine();
  record('1');
  const before = engine.depends();
  await engine.draftBoard(draft);
  await engine.draftBoard(draft);
  assert.strictEqual(engine.depends(), before);
  record('2');
  assert.notStrictEqual(engine.depends(), before);
  await engine.draftBoard(draft);

  assert.strictEqual(source.history.mock.calls.length, 2);
  assert.deepStrictEqual(source.draft.mock.calls.map(([r]) => (r as { history: number }).history), [1, 1, 2]);
});

test('matches recorded while a question is on the way drop it', async () => {
  const { engine, source, record } = fakeEngine();
  record('1');
  source.draft.mockImplementationOnce(async () => { record('2'); throw new Error('history out of date'); });

  await assert.rejects(engine.draftBoard(draft), StaleBase);
});

test('what to buy has nothing to do with the saved matches: they are not sent', async () => {
  const { engine, source, record } = fakeEngine();
  record('1');
  await engine.champion({ championId: 'Ahri', enemyId: null, enemyIds: [], role: 'MIDDLE' });

  assert.strictEqual(source.history.mock.calls.length, 0);
});
