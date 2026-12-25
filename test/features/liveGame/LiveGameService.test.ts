// A whole match of 40 minutes through the app, recorded and read back (needs `npm run
// fetch-data`).
import { afterEach, beforeEach, test, vi } from 'vitest';
import assert from 'node:assert';
import * as demo from '../../../src/core/demo/index.ts';
import { adviceKey, advisedOf } from '../../../src/core/history/moments/advised.ts';
import { readMoments } from '../../../src/core/history/moments/readMoments.ts';
import type { GameMode } from '../../../src/core/lcu/types.ts';
import type { MatchRequest } from '../../../src/core/recommendation/generatedTypes.ts';
import { matchInput } from '../../../src/features/liveGame/gameModel.ts';
import { momentRequest } from '../../../src/features/liveGame/momentRequest.ts';
import type { MatchHistoryService } from '../../../src/features/matchHistory/MatchHistoryService.ts';
import { fixture } from '../../helpers.ts';
import { db, identities, item } from '../../core/history/moments/games.ts';
import { fakeAnswer, matchApp } from './fakeMatchApp.ts';

const game = vi.hoisted(() => ({ read: async (): Promise<unknown> => null }));
vi.mock('../../../src/platform/index.ts', async (original) => ({
  ...(await original<object>()),
  liveGameData: () => game.read(),
  nativeEvents: { overlayMoved: async () => () => {}, overlayMoveButton: async () => () => {} },
  registerHotkeys: async () => [],
  widgetWindow: { scale: async () => {}, place: async () => {}, apply: async () => {}, reload: async () => {} },
  windowMessages: { send: async () => {}, listen: async () => () => {} },
}));

const DIR = 'profiles/a/moments';
const MINUTES = 40;

beforeEach(() => { vi.useFakeTimers(); vi.setSystemTime(Date.parse('2026-12-24T21:00:00Z')); });
afterEach(() => { vi.useRealTimers(); });

// The screen's question with the names a moment does not keep replaced, as the replay has them.
function nameless({ me, allies, enemies, buildGold }: MatchRequest) {
  let n = 0;
  return { me: { ...me, name: 'me' }, allies: allies.map((a) => ({ ...a, name: a.name === me.name ? 'me' : `ally${++n}` })), enemies, buildGold };
}

async function playWholeMatch() {
  const app = await matchApp(game);
  // What the player's history taught about the champion goes along with every question.
  app.history.record({
    id: '1', championId: 'Ahri', opponentId: 'Zed', items: [item('Void Staff')], win: true, enemies: [{ championId: 'Zed', position: 'MIDDLE', items: [] }],
  } as Parameters<typeof app.history.record>[0]);
  const start = Date.now();
  game.read = async () => demo.snapshot(db, (Date.now() - start) / 1000);
  app.phase('InProgress');
  await vi.advanceTimersByTimeAsync(MINUTES * 60_000);
  app.phase('EndOfGame');
  await vi.advanceTimersByTimeAsync(100);
  const [name, ...rest] = await app.storage.list(DIR);
  assert.deepStrictEqual(rest, []);
  const text = (await app.storage.read(`${DIR}/${name}`))!;
  return { ...app, name, text, file: readMoments(text)! };
}

test('every moment of a recorded match asks the engine again as the screen asked it', async () => {
  const { file, asked, text } = await playWholeMatch();
  const screen = new Set(asked.map((request) => JSON.stringify(nameless(request))));
  const answered = file.moments.map((moment, at) => ({ moment, at })).filter(({ moment }) => moment.advice);

  for (const { moment, at } of answered) {
    const { input, history } = momentRequest(file, at);
    assert.ok(screen.has(JSON.stringify(input)), `the screen never asked moment ${at}`);
    const { context, ...advice } = moment.advice!;
    assert.deepStrictEqual(advisedOf(fakeAnswer(input, history), input.buildGold), advice);
    assert.strictEqual(file.contexts[context].release, 7);
  }
  // Nothing the screen was told is missing.
  const kept = new Set(answered.map(({ moment }) => adviceKey(moment.advice!)));
  for (const request of asked) {
    const told = fakeAnswer(request, [{ items: [item('Void Staff')] }]);
    assert.ok(kept.has(adviceKey(advisedOf(told, request.buildGold))));
  }
  assert.ok(!text.includes('#') && identities().every((identity) => !text.includes(identity)));

  const gaps = file.moments.slice(1).map((moment, i) => moment.t - file.moments[i].t);
  assert.ok(Math.max(...gaps) <= 123, `${Math.max(...gaps)} s without a moment`);
  console.log(`${MINUTES} min: ${file.moments.length} moments, ${answered.length} with advice, ${(text.length / 1024).toFixed(0)} KiB, `
    + `${(text.length / file.moments.length / 1024).toFixed(1)} KiB per moment, ${asked.length} questions`);
});

for (const [how, erase] of [
  ['deleting its entry', (history: MatchHistoryService) => history.remove('555')],
  ['clearing the history', (history: MatchHistoryService) => history.clear()],
] as const) {
  test(`the file goes with its history entry, and ${how} empties it`, async () => {
    const { file, name, history, storage } = await playWholeMatch();
    assert.strictEqual(name, '20261224T210000Z_Ahri_555.json');
    assert.deepStrictEqual([file.match.historyId, file.match.mode, file.match.short], ['555', 'rankedSolo', false]);
    assert.strictEqual(history.store.get().history[0].id, '555');

    erase(history);
    await history.moments.remove('none');

    const [freed] = await storage.list(DIR);
    assert.deepStrictEqual([freed, await storage.read(`${DIR}/${freed}`)], ['free-20261224T210000Z.json', '']);
  });
}

test('a custom game is recorded and stays out of the history', async () => {
  const app = await matchApp(game, fixture<GameMode>({ key: 'custom', queueId: -1, supported: true, recorded: false }));
  const start = Date.now();
  game.read = async () => demo.snapshot(db, 600 + (Date.now() - start) / 1000);
  app.phase('InProgress');
  await vi.advanceTimersByTimeAsync(5 * 60_000);
  app.phase('EndOfGame');
  await app.history.moments.remove('none');

  const [name] = await app.storage.list(DIR);
  const { match, moments } = readMoments(await app.storage.read(`${DIR}/${name}`))!;
  assert.deepStrictEqual([match.mode, match.historyId, app.history.store.get().history], ['custom', null, []]);
  assert.ok(moments.some((m) => m.advice));
});

test('the simulated match is never recorded', async () => {
  const { live, engine, storage, history } = await matchApp(game);
  assert.ok(live.startDemo());
  await vi.advanceTimersByTimeAsync(60_000);
  // The match view asks about the simulated match too.
  const shown = live.store.get().game!;
  await engine.match(matchInput({ ...shown, me: shown.me! }, shown.me!.gold));
  live.stopDemo();
  await history.moments.remove('none');

  assert.deepStrictEqual(await storage.list(DIR), []);
});
