// What the screens ask of the engine: once per question, never an answer of another database,
// and with the client's rune pages when the engine wants them.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import { PATIENCE, type ChampionInput, type DraftInput, type MatchInput } from '../../../src/features/builds/EngineService.ts';
import { StaleBase } from '../../../src/features/builds/StaleBase.ts';
import { fixture } from '../../helpers.ts';
import { deferred } from '../../renderHook.ts';
import { answered, CLIENT_PAGE, fakeEngine } from './fakeEngine.ts';

const request = { team: {} };
const champion: ChampionInput = { championId: 'Ahri', enemyId: null, enemyIds: [], role: 'MIDDLE' };
const draft: DraftInput = { live: false, allies: [], enemies: [], bans: [], myRole: null, marked: null };
const nothing = () => {};

test('the same question goes to Rust once, also while the first is on the way', async () => {
  const { engine, source } = fakeEngine();
  const answer = deferred<unknown>();
  source.loading.mockReturnValue(answer.promise);
  const both = Promise.all([engine.loading(request), engine.loading(request)]);
  answer.resolve(answered('first'));

  assert.deepStrictEqual(await both, ['first', 'first']);
  assert.strictEqual(await engine.loading(request), 'first');
  assert.strictEqual(source.loading.mock.calls.length, 1);
});

test('an answer of another database is refused, and the question is asked again', async () => {
  const { engine, source, data } = fakeEngine();
  source.loading.mockResolvedValueOnce(answered('newer release', 2, 1));
  await assert.rejects(engine.loading(request), StaleBase);
  source.loading.mockResolvedValueOnce(answered('repaired', 1, 2));
  await assert.rejects(engine.loading(request), StaleBase);

  source.loading.mockResolvedValueOnce(answered('on screen'));
  assert.strictEqual(await engine.loading(request), 'on screen');
  // Another database on screen: the answer of the one before does not serve.
  Object.assign(data, { version: 2, release: 2 });
  source.loading.mockResolvedValueOnce(answered('of release 2', 2, 1));
  assert.strictEqual(await engine.loading(request), 'of release 2');
});

test('a failed question is not kept: the next one asks again', async () => {
  const { engine, source } = fakeEngine();
  source.loading.mockRejectedValueOnce(new Error('no database'));

  await assert.rejects(engine.loading(request), /no database/);
  assert.deepStrictEqual(await engine.loading(request), { opponent: null });
});

test('other saved matches are uploaded again and make another question', async () => {
  const { engine, source, record } = fakeEngine();
  record('1');
  const before = engine.depends();
  await engine.draftBoard(draft);
  await engine.draftBoard(draft);
  record('2');
  assert.notStrictEqual(engine.depends(), before);
  await engine.draftBoard(draft);

  assert.strictEqual(source.history.mock.calls.length, 2);
  assert.deepStrictEqual(source.draft.mock.calls.map(([r]) => (r as { history: number }).history), [1, 2]);
});

test('matches recorded while a question is on the way drop it', async () => {
  const { engine, source, record } = fakeEngine();
  record('1');
  source.draft.mockImplementationOnce(async () => { record('2'); throw new Error('history out of date'); });

  await assert.rejects(engine.draftBoard(draft), StaleBase);
});

test('what to buy has nothing to do with the saved matches: they are not sent, and change nothing', async () => {
  const { engine, source, record } = fakeEngine();
  record('1');
  await engine.champion(champion, nothing);
  record('2');
  await engine.champion(champion, nothing);

  assert.deepStrictEqual([source.history.mock.calls.length, source.champion.mock.calls.length], [0, 1]);
  assert.ok(!('history' in (source.champion.mock.calls[0][0] as object)));
});

test('pages the engine wants are read and the question asked again; a quick client shows no first answer', async () => {
  vi.useFakeTimers();
  const { engine, source, client, wantPages } = fakeEngine();
  client.connected = true;
  wantPages('champion');
  const partial: unknown[] = [];
  const answer = await engine.champion(champion, (first) => partial.push(first));
  await vi.advanceTimersByTimeAsync(PATIENCE);

  assert.deepStrictEqual([partial.length, source.champion.mock.calls.length, answer.pagesUnread], [0, 2, undefined]);
  await engine.champion(champion, nothing);
  assert.deepStrictEqual([source.champion.mock.calls.length, client.lcu.get.mock.calls.length], [2, 1]);
  vi.useRealTimers();
});

test('a client slow with its pages does not hold the first answer back for long', async () => {
  vi.useFakeTimers();
  const { engine, client, wantPages } = fakeEngine();
  client.connected = true;
  wantPages('champion');
  const pages = deferred<unknown>();
  client.lcu.get.mockReturnValue(pages.promise);
  const partial: unknown[] = [];
  const answer = engine.champion(champion, (first) => partial.push(first));

  await vi.advanceTimersByTimeAsync(PATIENCE - 1);
  assert.strictEqual(partial.length, 0);
  await vi.advanceTimersByTimeAsync(1);
  assert.strictEqual(partial.length, 1);
  pages.resolve([CLIENT_PAGE]);
  assert.strictEqual(((await answer) as unknown as { pages: { MIDDLE: unknown[] } }).pages.MIDDLE.length, 1);
  vi.useRealTimers();
});

test('an answer after a failed read says so, and the client is read again the next time', async () => {
  const { engine, client, wantPages } = fakeEngine();
  client.connected = true;
  wantPages('champion');
  client.lcu.get.mockRejectedValueOnce(new Error('404'));
  const failed = await engine.champion(champion, nothing);
  const again = await engine.champion(champion, nothing);

  assert.deepStrictEqual([failed.pagesUnread, again.pagesUnread, client.lcu.get.mock.calls.length], [true, undefined, 2]);
  assert.strictEqual((again as unknown as { pages: { MIDDLE: unknown[] } }).pages.MIDDLE.length, 1);
});

test('whoever records the match is told what was asked and answered, with the pages, and nothing more is asked', async () => {
  const { engine, source, client, wantPages } = fakeEngine();
  client.connected = true;
  wantPages('match');
  const told: unknown[] = [];
  engine.onMatch = (input, answer, pages) => told.push([input, answer.wantedPages, pages?.MIDDLE?.length]);
  const input = fixture<MatchInput>({ me: { championId: 'Ahri' }, allies: [], enemies: [], buildGold: 0 });

  await engine.match(input, nothing, false);

  assert.deepStrictEqual(told, [[input, null, 1]]);
  assert.strictEqual(source.match.mock.calls.length, 2);
});
