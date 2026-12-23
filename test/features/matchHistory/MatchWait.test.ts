// Which match has just ended, and the client's list asked again until it shows up.
import { afterEach, beforeEach, test, vi } from 'vitest';
import assert from 'node:assert';
import type { EndedMatch } from '../../../src/features/matchHistory/endedMatch.ts';
import { MatchWait, RETRIES, RETRY_MS } from '../../../src/features/matchHistory/MatchWait.ts';

beforeEach(() => { vi.useFakeTimers({ now: 1_000_000 }); });
afterEach(() => { vi.useRealTimers(); });

// The session's answer is one microtask away.
const flush = () => vi.advanceTimersByTimeAsync(0);
const wait = (retries: number) => vi.advanceTimersByTimeAsync(retries * RETRY_MS);

function setup(gameMode = 'CLASSIC') {
  const state = { connected: true, arrived: false, gameId: 7, refreshes: 0, ended: null as EndedMatch | null };
  const client = {
    get connected() { return state.connected; },
    lcu: { get: async () => ({ gameData: { gameId: state.gameId, queue: { gameMode } } }) },
  };
  const matchWait = new MatchWait(client, {
    refresh: () => { state.refreshes += 1; },
    arrived: () => state.arrived,
    changed: (ended) => { state.ended = ended; },
  });
  const phase = async (...phases: string[]) => { for (const p of phases) { matchWait.onPhase(p); await flush(); } };
  return { state, matchWait, phase };
}

test('a running match is not waited for; its end is, under the id of its session', async () => {
  const { state, phase } = setup();
  await phase('InProgress', 'Reconnect', 'InProgress');
  assert.strictEqual(state.ended, null);
  await phase('WaitingForStats');
  assert.deepStrictEqual(state.ended, { gameId: '7', recordId: null, unlisted: false, at: 1_000_000 });
});

test('the list is asked again every fifteen seconds, eight times at most', async () => {
  const { state, phase } = setup();
  await phase('InProgress', 'WaitingForStats', 'PreEndOfGame', 'EndOfGame', 'Lobby');
  await vi.advanceTimersByTimeAsync(RETRY_MS - 1);
  assert.strictEqual(state.refreshes, 0);
  await vi.advanceTimersByTimeAsync(1);
  assert.strictEqual(state.refreshes, 1);
  await wait(20);
  assert.strictEqual(state.refreshes, RETRIES);
  assert.strictEqual(RETRIES, 8);
  assert.strictEqual(RETRY_MS, 15_000);
  assert.strictEqual(vi.getTimerCount(), 0);
});

test('the asking stops when the match arrives', async () => {
  const { state, matchWait, phase } = setup();
  await phase('InProgress', 'EndOfGame');
  await wait(2);
  matchWait.settle();
  assert.strictEqual(vi.getTimerCount(), 1);
  state.arrived = true;
  matchWait.settle();
  assert.strictEqual(vi.getTimerCount(), 0);
  assert.strictEqual(state.refreshes, 2);
});

test('the asking stops when the client closes, and the match stays awaited', async () => {
  const { state, phase } = setup();
  await phase('InProgress', 'WaitingForStats');
  state.connected = false;
  await phase('None');
  assert.strictEqual(vi.getTimerCount(), 0);
  assert.strictEqual(state.ended?.gameId, '7');
});

test('another match drops the wait and its timer', async () => {
  const { state, phase } = setup();
  await phase('InProgress', 'EndOfGame', 'Lobby', 'ChampSelect');
  state.gameId = 8;
  await phase('GameStart', 'InProgress');
  assert.strictEqual(state.ended, null);
  assert.strictEqual(vi.getTimerCount(), 0);
  await phase('WaitingForStats');
  assert.strictEqual(state.ended!.gameId, '8');
});

test('the app opened after the match also knows which one ended', async () => {
  const { state, phase } = setup();
  await phase('EndOfGame');
  assert.strictEqual(state.ended!.gameId, '7');
  assert.strictEqual(vi.getTimerCount(), 1);
});

test('a session that names the match only after it ends still starts the asking', async () => {
  const { state, phase } = setup();
  state.gameId = 0;
  await phase('InProgress');
  state.gameId = 7;
  await phase('WaitingForStats');
  assert.strictEqual(state.ended!.gameId, '7');
  assert.strictEqual(vi.getTimerCount(), 1);
});

test('a match the list already has when the app opens is not asked for', async () => {
  const { state, phase } = setup();
  state.arrived = true;
  await phase('EndOfGame');
  assert.strictEqual(vi.getTimerCount(), 0);
});

test('a lobby alone is not the end of a match', async () => {
  const { state, phase } = setup();
  await phase('Lobby', 'Matchmaking', 'ChampSelect', 'Lobby');
  assert.strictEqual(state.ended, null);
  assert.strictEqual(vi.getTimerCount(), 0);
});

test('a Practice Tool match is never asked for', async () => {
  const { state, phase } = setup('PRACTICETOOL');
  await phase('InProgress', 'Lobby');
  assert.strictEqual(state.ended!.unlisted, true);
  assert.strictEqual(vi.getTimerCount(), 0);
});

test('the record the app saves is kept with the ended match', async () => {
  const { state, matchWait, phase } = setup();
  await phase('InProgress', 'EndOfGame');
  matchWait.recorded('rec');
  assert.strictEqual(state.ended!.recordId, 'rec');
  matchWait.clear();
  assert.strictEqual(state.ended, null);
  assert.strictEqual(vi.getTimerCount(), 0);
});
