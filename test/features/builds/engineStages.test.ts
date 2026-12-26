// What a screen gets while its answer is worked out: what is there at once, the runes, the items,
// then why each of them; and what a question taken over by a newer one leaves behind.
import { afterEach, beforeEach, test, vi } from 'vitest';
import assert from 'node:assert';
import type { Progress } from '../../../src/core/recommendation/generatedTypes.ts';
import { HOLD, type ChampionInput, type MatchInput } from '../../../src/features/builds/EngineService.ts';
import { StaleBase } from '../../../src/features/builds/StaleBase.ts';
import { fixture } from '../../helpers.ts';
import { deferred } from '../../renderHook.ts';
import { answered, fakeEngine } from './fakeEngine.ts';

const champion: ChampionInput = { championId: 'Ahri', enemyId: null, enemyIds: [], role: 'MIDDLE' };
const input = fixture<MatchInput>({ me: { championId: 'Ahri' }, allies: [], enemies: [], buildGold: 0 });
const at = (progress: Progress) => answered({ kit: null, items: { progress } });
type Told = { items: { progress: Progress } };
const progress = (answer: unknown) => (answer as Told).items.progress;

beforeEach(() => { vi.useFakeTimers(); });
afterEach(() => { vi.useRealTimers(); });

// Each stage answers when the test says so.
function slow(command: 'champion' | 'match') {
  const app = fakeEngine();
  const stages = { quick: deferred<unknown>(), runes: deferred<unknown>(), items: deferred<unknown>(), whole: deferred<unknown>() };
  app.source[command].mockImplementation((_request, items) => stages[items as Progress].promise);
  const shown: Progress[] = [];
  // In a match what was brought was brought: what is there at once is past the runes.
  const reached = (stage: Progress) => (command === 'match' && stage === 'quick' ? 'runes' : stage);
  const give = async (stage: Progress) => { stages[stage].resolve(at(reached(stage))); await vi.advanceTimersByTimeAsync(0); };
  return { ...app, stages, shown, give, show: (partial: unknown) => { shown.push(progress(partial)); } };
}

test('a page shows what is there at once, then the runes, the items and why each of them', async () => {
  const { engine, source, shown, show, give } = slow('champion');
  const answer = engine.champion(champion, show);

  await give('quick');
  assert.deepStrictEqual(shown, ['quick']);
  await give('runes');
  await give('items');
  assert.deepStrictEqual(shown, ['quick', 'runes', 'items']);
  await give('whole');
  assert.strictEqual(progress(await answer), 'whole');
  assert.deepStrictEqual(shown, ['quick', 'runes', 'items']);

  // Kept from then on, whole.
  assert.strictEqual(progress(await engine.champion(champion, show)), 'whole');
  assert.deepStrictEqual([source.champion.mock.calls.length, shown.length], [4, 3]);
});

test('a screen nobody looks at any more asks for no other step', async () => {
  const { engine, source, give } = slow('champion');
  const answer = engine.champion(champion, () => false);
  await Promise.all([assert.rejects(answer, StaleBase), give('quick')]);

  assert.strictEqual(source.champion.mock.calls.length, 1);
});

test('a question already answered is whole at once and asks nothing more', async () => {
  const { engine, source } = fakeEngine();
  const shown: unknown[] = [];
  source.champion.mockResolvedValue(at('whole'));

  await engine.champion(champion, (partial) => shown.push(partial));

  assert.deepStrictEqual([shown.length, source.champion.mock.calls.length], [0, 1]);
});

test('a match on screen waits a little before its last recommendation takes the new state in', async () => {
  const quick = slow('match');
  void quick.engine.match(input, quick.show, true);
  await quick.give('quick');
  await vi.advanceTimersByTimeAsync(HOLD - 1);
  await quick.give('items');
  await vi.advanceTimersByTimeAsync(HOLD);
  assert.deepStrictEqual(quick.shown, ['items']);

  const late = slow('match');
  void late.engine.match(input, late.show, true);
  await late.give('quick');
  await vi.advanceTimersByTimeAsync(HOLD);
  assert.deepStrictEqual(late.shown, ['runes']);

  // With nothing on screen there is nothing to wait for.
  const first = slow('match');
  void first.engine.match(input, first.show, false);
  await first.give('quick');
  assert.deepStrictEqual(first.shown, ['runes']);
});

test('the match is recorded once, with the items worked out and not what stood in for them', async () => {
  const { engine, give, show } = slow('match');
  const told: Progress[] = [];
  engine.onMatch = (_input, answer) => told.push(progress(answer));
  const answer = engine.match(input, show, false);

  await give('quick');
  assert.deepStrictEqual(told, []);
  await give('items');
  assert.deepStrictEqual(told, ['items']);
  await give('whole');
  await answer;
  assert.deepStrictEqual(told, ['items']);
});

test('a question a newer one took over is dropped without a word, and asked again when it comes back', async () => {
  const { engine, source } = fakeEngine();
  source.champion.mockImplementation(async (_request, items) => {
    if (items === 'quick') return at('quick');
    throw new Error('superseded by a newer question');
  });
  await assert.rejects(engine.champion(champion, () => {}), StaleBase);

  source.champion.mockResolvedValue(at('whole'));
  assert.strictEqual(progress(await engine.champion(champion, () => {})), 'whole');
});

test('another failure while the items are worked out is told as it is', async () => {
  const { engine, source } = fakeEngine();
  source.champion.mockImplementation(async (_request, items) => {
    if (items === 'quick') return at('quick');
    throw new Error('no answer');
  });

  await assert.rejects(engine.champion(champion, () => {}), /no answer/);
});
