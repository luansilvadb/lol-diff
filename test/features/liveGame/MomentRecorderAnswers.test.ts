// What the file says was on screen, answer by answer.
import { afterEach, beforeEach, test, vi } from 'vitest';
import assert from 'node:assert';
import type { PlayingGame } from '../../../src/core/live/types.ts';
import { matchInput } from '../../../src/features/liveGame/gameModel.ts';
import { momentRequest } from '../../../src/features/liveGame/momentRequest.ts';
import type { MomentRecorder } from '../../../src/features/liveGame/MomentRecorder.ts';
import { answer, item } from '../../core/history/moments/games.ts';
import { app, START } from './recorderApp.ts';

const [phage, boots] = [item('Phage'), item("Sorcerer's Shoes")];
const told = { pages: null, history: [], release: 1, revision: 1 };

beforeEach(() => { vi.useFakeTimers({ toFake: ['Date'] }); vi.setSystemTime(START); });
afterEach(() => { vi.useRealTimers(); });

// The screen answering `order` about that poll, asked with that gold.
const advise = (recorder: MomentRecorder, game: PlayingGame, order: number[], gold = 500) =>
  recorder.advised(matchInput(game, gold), answer(order, order[0]), told);

test('a recommendation that comes back is recorded again, and each is replayed with its own gold', async () => {
  const { recorder, play, saved } = app();
  advise(recorder, play(600, []), [phage], 500);
  advise(recorder, play(603, []), [boots], 600);
  advise(recorder, play(606, []), [phage], 700);
  // Nobody asks about this one: the third answer is still on screen.
  play(726, []);
  recorder.pause();

  const [{ file }] = await saved();
  assert.deepStrictEqual(file.moments.map((m) => m.advice?.order), [[phage], [boots], [phage], undefined]);
  assert.deepStrictEqual(file.moments.map((_, at) => momentRequest(file, at).input.buildGold), [500, 600, 700, 700]);
});

test('an answer that comes after the one of a later poll was never on screen and is left out', async () => {
  const { recorder, play, saved } = app();
  const first = play(600, []);
  advise(recorder, play(603, [phage]), [boots]);
  advise(recorder, first, [phage]);
  recorder.pause();

  const [{ file }] = await saved();
  assert.deepStrictEqual(file.moments.map((m) => m.advice?.order), [undefined, [boots]]);
});

test('an answer that comes after the moment of a later poll keeps its place in time', async () => {
  const { recorder, play, saved } = app();
  advise(recorder, play(600, []), [phage]);
  const unanswered = play(603, []);
  const bought = play(606, [phage]);
  advise(recorder, unanswered, [boots]);
  advise(recorder, bought, [phage]);
  recorder.pause();

  const [{ file }] = await saved();
  assert.deepStrictEqual(file.moments.map((m) => [m.t, m.advice?.order]), [[600, [phage]], [603, [boots]], [606, [phage]]]);
});
