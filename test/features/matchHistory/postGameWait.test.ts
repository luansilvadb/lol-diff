// From the end of a match to its data on the post-game screen, with a client that lists it late.
import { afterEach, beforeEach, test, vi } from 'vitest';
import assert from 'node:assert';
import type { RawJson } from '../../../src/core/shared/json.ts';
import type { ClientService } from '../../../src/features/client/index.ts';
import type { DatabaseService } from '../../../src/features/database/index.ts';
import { latestMatch } from '../../../src/features/matchHistory/latestMatch.ts';
import { MatchHistoryService } from '../../../src/features/matchHistory/MatchHistoryService.ts';
import { fixture, loadDatabase, nodeStorage, tempDir } from '../../helpers.ts';

beforeEach(() => { vi.useFakeTimers({ now: Date.parse('2026-05-01T20:00:00Z') }); });
afterEach(() => { vi.useRealTimers(); });

const listed = (gameId: number, minutesAgo: number) => ({
  gameId, queueId: 420, gameMode: 'CLASSIC', gameCreation: Date.now() - minutesAgo * 60_000, gameDuration: 1800,
  participantIdentities: [{ participantId: 1, player: { puuid: 'me' } }],
  participants: [{ participantId: 1, teamId: 100, championId: 103, stats: { win: true } }],
});

async function setup() {
  const games: RawJson[] = [listed(1, 200)];
  const phases: ((phase: string) => void)[] = [];
  const client = fixture<ClientService>({
    connected: true,
    onPhase: (fn: (phase: string) => void) => phases.push(fn),
    lcu: {
      get: async (url: string) => {
        if (url.includes('gameflow')) return { gameData: { gameId: 2 } };
        if (url.includes('/matches?')) return { games: { games: url.includes('begIndex=0&') ? games : [] } };
        return games.find((g) => url.endsWith(`/games/${g.gameId}`));
      },
    },
  });
  const service = new MatchHistoryService(nodeStorage(tempDir()), client, fixture<DatabaseService>({ data: { db: loadDatabase() } }));
  await service.useProfile('profiles/me', 'me');
  await service.refresh();
  const phase = async (name: string) => { phases.forEach((fn) => fn(name)); await vi.advanceTimersByTimeAsync(0); };
  const screen = (name: string) => {
    const { matches, history, ended } = service.store.get();
    return latestMatch(matches.games, history, 'me', name, Date.now(), ended);
  };
  return { service, games, phase, screen };
}

test('the screen waits for the match that ended and shows it by itself', async () => {
  const { games, phase, screen } = await setup();
  assert.strictEqual(screen('Lobby').game?.id, 1);
  await phase('InProgress');
  await vi.advanceTimersByTimeAsync(30 * 60_000);
  await phase('WaitingForStats');
  assert.deepStrictEqual(screen('WaitingForStats'), { game: null, player: null, record: null, pending: true });
  await phase('EndOfGame');
  await vi.advanceTimersByTimeAsync(30_000);
  assert.strictEqual(screen('EndOfGame').game, null);

  games.unshift(listed(2, 32));
  await vi.advanceTimersByTimeAsync(15_000);
  assert.strictEqual(screen('EndOfGame').game?.id, 2);
  assert.strictEqual(screen('EndOfGame').pending, false);
  assert.strictEqual(vi.getTimerCount(), 0);
});

test('another account does not inherit the wait', async () => {
  const { service, phase } = await setup();
  await phase('InProgress');
  await phase('EndOfGame');
  assert.ok(service.store.get().ended);
  await service.useProfile('profiles/other', 'other');
  assert.strictEqual(service.store.get().ended, null);
  assert.strictEqual(vi.getTimerCount(), 0);
});
