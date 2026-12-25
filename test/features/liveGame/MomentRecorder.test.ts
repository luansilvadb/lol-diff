// The match recorded as it is played: what reaches the disk and when, and what survives closing
// the app.
import { afterEach, beforeEach, test, vi } from 'vitest';
import assert from 'node:assert';
import { MomentFiles } from '../../../src/core/history/moments/MomentFiles.ts';
import { readMoments } from '../../../src/core/history/moments/readMoments.ts';
import type { GameMode } from '../../../src/core/lcu/types.ts';
import type { PlayingGame } from '../../../src/core/live/types.ts';
import { matchInput } from '../../../src/features/liveGame/gameModel.ts';
import { momentRequest } from '../../../src/features/liveGame/momentRequest.ts';
import { MomentRecorder, SAVE_EVERY_MS } from '../../../src/features/liveGame/MomentRecorder.ts';
import { fixture, nodeStorage, tempDir } from '../../helpers.ts';
import { answer, db, held, item, ranked } from '../../core/history/moments/games.ts';

const DIR = 'profiles/a/moments';
const data = { db };
const [phage, boots] = [item('Phage'), item("Sorcerer's Shoes")];
const mode = (key: string) => fixture<GameMode>({ key, queueId: -1, recorded: false });

beforeEach(() => { vi.useFakeTimers({ toFake: ['Date'] }); vi.setSystemTime(Date.parse('2026-12-24T21:00:00Z')); });
afterEach(() => { vi.useRealTimers(); });

function app(storage = nodeStorage(tempDir())) {
  const write = vi.spyOn(storage, 'write');
  const files = new MomentFiles(storage);
  files.use('profiles/a');
  const recorder = new MomentRecorder(files);
  // Operations on the folder queue up: one that deletes nothing ends after all of them.
  const settle = () => files.remove('none');
  const saved = async () => {
    await settle();
    const names = (await storage.list(DIR)).sort();
    return Promise.all(names.map(async (name) => ({ name, file: readMoments(await storage.read(`${DIR}/${name}`))! })));
  };
  // A poll at game time `t`, the wall clock moving with the game.
  const play = (t: number, items: number[], gameMode = ranked, result: string | null = null) => {
    vi.setSystemTime(Date.parse('2026-12-24T21:00:00Z') + t * 1000);
    const game: PlayingGame = { ...held(t, items), result };
    recorder.update(game, gameMode, data);
    return game;
  };
  return { storage, write, files, recorder, saved, play };
}

test('the file is written at the start and then no more often than every few seconds', async () => {
  const { write, play, saved } = app();
  play(600, []);
  play(603, [phage]);
  play(606, [phage, boots]);
  await saved();
  assert.strictEqual(write.mock.calls.length, 1);

  play(600 + SAVE_EVERY_MS / 1000, [phage, boots]);
  const [{ file }] = await saved();
  assert.strictEqual(write.mock.calls.length, 2);
  assert.strictEqual(file.moments.length, 3);

  // Quiet polls write nothing.
  for (let t = 613; t < 700; t += 3) play(t, [phage, boots]);
  await saved();
  assert.strictEqual(write.mock.calls.length, 2);
});

test('leaving the match and its result write all of it at once', async () => {
  const { recorder, play, saved } = app();
  play(600, []);
  play(603, [phage]);
  recorder.pause();
  assert.strictEqual((await saved())[0].file.moments.length, 2);

  play(606, [phage, boots]);
  play(609, [phage, boots], ranked, 'Win');
  const [{ file }] = await saved();
  assert.deepStrictEqual([file.moments.length, file.match.result, file.match.duration], [3, 'Win', 609]);
});

test('an answer is kept only when it was asked about this match, and can be asked again from the file', async () => {
  const { recorder, play, saved } = app();
  const game = play(600, [phage]);
  const input = matchInput(game, 450);
  const told = { pages: { MIDDLE: [{ selectedPerkIds: [8112] }] }, history: [], release: 3, revision: 2 };

  // A question about another game (the sample of the settings) is not of this match.
  recorder.advised(matchInput(held(600, [boots]), 450), answer([boots], boots), told);
  recorder.advised(input, answer([boots], boots), told);
  recorder.pause();

  const [{ file }] = await saved();
  assert.deepStrictEqual(file.moments.map((m) => [m.why, m.advice?.order]), [[['start', 'advice'], [boots]]]);
  assert.deepStrictEqual(file.contexts, [{ release: 3, revision: 2, pages: told.pages, learned: [] }]);
  const replay = momentRequest(file, 0);
  assert.deepStrictEqual([replay.input.buildGold, replay.input.me.gold, replay.input.me.items, replay.pages],
    [450, game.me.gold, [phage], told.pages]);
});

for (const [name, gameMode, seconds, short] of [
  ['a custom game', mode('custom'), 900, false], ['the Practice Tool', mode('practice'), 900, false], ['a remake', ranked, 120, true],
] as const) {
  test(`${name} is recorded, marked as what it is`, async () => {
    const { recorder, play, saved } = app();
    play(seconds, [phage], gameMode);
    recorder.pause();

    const [{ file }] = await saved();
    assert.deepStrictEqual([file.match.mode, file.match.short, file.match.historyId, file.moments.length], [gameMode.key, short, null, 1]);
  });
}

test('reopened in the middle of a match, the app goes on with its file', async () => {
  const before = app();
  before.play(600, []);
  before.play(603, [phage]);
  before.recorder.pause();
  await before.saved();

  const after = app(before.storage);
  after.play(900, [phage, boots]);
  after.recorder.pause();

  const files = await after.saved();
  assert.strictEqual(files.length, 1);
  assert.deepStrictEqual(files[0].file.moments.map((m) => [m.t, m.why]), [[600, ['start']], [603, ['items']], [900, ['resume']]]);
  assert.strictEqual(files[0].name, '20261224T210000Z_Ahri.json');
});

test('the next match gets its own file, in the same run or after a restart', async () => {
  const first = app();
  first.play(600, []);
  // The game clock went back: another match.
  vi.setSystemTime(Date.parse('2026-12-24T22:00:00Z'));
  first.recorder.update(held(5, []), ranked, data);
  first.recorder.pause();
  assert.strictEqual((await first.saved()).length, 2);

  const after = app(first.storage);
  vi.setSystemTime(Date.parse('2026-12-24T23:00:00Z'));
  after.recorder.update(held(900, []), ranked, data);
  assert.strictEqual((await after.saved()).length, 3);
});

test('a match that goes into the history is tied to its entry', async () => {
  const { recorder, play, saved } = app();
  play(1500, [phage], ranked, 'Win');
  recorder.link('77', 'Zed');
  recorder.link('88', 'Ahri');

  const [{ name, file }] = await saved();
  assert.deepStrictEqual([name, file.match.historyId], ['20261224T210000Z_Ahri_88.json', '88']);
});
