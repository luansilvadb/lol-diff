// A match from the first poll to its end: which ones go into the history (needs `npm run fetch-data`).
import { afterEach, beforeEach, test, vi } from 'vitest';
import assert from 'node:assert';
import * as demo from '../../../src/core/demo/index.ts';
import type { HistoryEntry } from '../../../src/core/history/types.ts';
import type { ClientService } from '../../../src/features/client/index.ts';
import type { DatabaseService } from '../../../src/features/database/index.ts';
import { LiveGameService } from '../../../src/features/liveGame/LiveGameService.ts';
import type { MatchHistoryService } from '../../../src/features/matchHistory/index.ts';
import { fixture, loadDatabase } from '../../helpers.ts';

const game = vi.hoisted(() => ({ read: async (): Promise<unknown> => null }));
vi.mock('../../../src/platform/index.ts', async (original) => ({ ...(await original<object>()), liveGameData: () => game.read() }));

const db = loadDatabase();
const ended = { gameId: 555, gameLength: 2400, teams: [{ isPlayerTeam: true, isWinningTeam: true }] };

beforeEach(() => { vi.useFakeTimers(); });
afterEach(() => { vi.useRealTimers(); });

function app(recorded = true) {
  let tell = (_phase: string) => {};
  const entries: HistoryEntry[] = [];
  const client = fixture<ClientService>({
    onPhase: (fn: typeof tell) => { tell = fn; }, mode: { queueId: 420, recorded }, roster: demo.roster(), supported: true, lcu: { get: async () => ended },
  });
  const history = fixture<MatchHistoryService>({ record: (entry: HistoryEntry) => entries.push(entry), refresh: async () => {} });
  const database = fixture<DatabaseService>({ data: { db, finishedBoots: new Set() } });
  const live = new LiveGameService(database, client, history, { live: false, roster: null });
  game.read = async () => demo.snapshot(db, 1200);
  const phase = (name: string) => { tell(name); return vi.advanceTimersByTimeAsync(5000); };
  return { live, entries, phase };
}

test('a match goes into the history when it ends, unless its mode is not recorded', async () => {
  for (const recorded of [true, false]) {
    const { live, entries, phase } = app(recorded);
    await phase('InProgress');
    assert.ok(live.store.get().game?.me);
    await phase('EndOfGame');

    assert.deepStrictEqual(entries.map((entry) => [entry.id, entry.win]), recorded ? [['555', true]] : []);
    assert.strictEqual(live.store.get().game, null);
  }
});

test('the simulated match is shown and never recorded', async () => {
  const { live, entries, phase } = app();
  assert.ok(live.startDemo());
  await vi.advanceTimersByTimeAsync(5000);
  assert.strictEqual(live.store.get().game?.demo, true);
  live.stopDemo();
  await phase('EndOfGame');

  assert.deepStrictEqual(entries, []);
});
