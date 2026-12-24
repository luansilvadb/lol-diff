// A sync must not ask the client for the same games for ever: a champion no database knows is read
// again once per database, and games known only from the list come first.
import { test } from 'vitest';
import assert from 'node:assert';
import { loadDatabase, nodeStorage, tempDir } from '../../helpers.ts';
import { matchDetail, syncMatches } from '../../../src/core/matches/clientHistory.ts';
import { compactGame } from '../../../src/core/matches/compactGame.ts';
import { MatchStore } from '../../../src/core/matches/MatchStore.ts';
import type { Db } from '../../../src/core/data/types.ts';
import type { Lcu } from '../../../src/core/lcu/types.ts';
import type { CompactGame } from '../../../src/core/matches/types.ts';

const db = loadDatabase();
const next: Db = { ...db, meta: { ...db.meta!, builtAt: '2100-01-01T00:00:00.000Z' } };
const UNKNOWN = 999999;

const raw = (gameId: number, players: number, championId = UNKNOWN) => ({
  gameId, queueId: 420, gameMode: 'CLASSIC', gameCreation: gameId * 1000, gameDuration: 1800, gameVersion: '15.9.1',
  participantIdentities: Array.from({ length: players }, (_, i) => ({ participantId: i + 1, player: { puuid: i ? `p${i}` : 'me' } })),
  participants: Array.from({ length: players }, (_, i) => ({ participantId: i + 1, teamId: i < 5 ? 100 : 200, championId, stats: {} })),
  teams: [],
});

interface Client { lcu: Lcu; asked: number[] }

// The list has the account's own player only; the details of a game have `players` of them.
function client({ ids = [2, 1], players = 10, fail = null as string | null } = {}): Client {
  const asked: number[] = [];
  const lcu: Lcu = {
    async get(endpoint) {
      if (endpoint.includes('/matches?begIndex=0')) return { games: { games: ids.map((id) => raw(id, 1)) } };
      if (endpoint.includes('/matches?')) return { games: { games: [] } };
      const id = Number(endpoint.split('/').pop());
      asked.push(id);
      if (fail) throw fail;
      return raw(id, players);
    },
    async request() { return null; },
  };
  return { lcu, asked };
}

const sync = async (store: MatchStore, database: Db, options: Parameters<typeof client>[0] = {}, details = 40) => {
  const { lcu, asked } = client(options);
  await syncMatches(lcu, database, store, 'me', { details });
  return asked;
};

test('a champion the database does not know is asked for once per database, restarts included', async () => {
  const storage = nodeStorage(tempDir());
  const open = () => new MatchStore(storage).use('profiles/me');
  assert.deepStrictEqual(await sync(await open(), db), [2, 1]);
  assert.deepStrictEqual(await sync(await open(), db), []);
  assert.deepStrictEqual(await sync(await open(), next), [2, 1]);
  assert.deepStrictEqual(await sync(await open(), next), []);
});

test('a history file written before is read again once, then left alone', async () => {
  const storage = nodeStorage(tempDir());
  const game = { id: 1, queueId: 420, type: 'solo', mode: 'CLASSIC', created: 1000, duration: 1800, version: '15.9', full: true, players: [{ pid: 1, puuid: 'me', champ: null }], teams: [] };
  await storage.write('profiles/me/matches.json', JSON.stringify({ lastSync: null, games: [game] }));
  const store = await new MatchStore(storage).use('profiles/me');
  assert.deepStrictEqual(await sync(store, db, { ids: [1] }), [1]);
  assert.deepStrictEqual(await sync(store, db, { ids: [1] }), []);
});

test('games known only from the list go before those read again', async () => {
  const store = await new MatchStore(null).use(null);
  await sync(store, db, { ids: [9] });
  assert.deepStrictEqual(await sync(store, next, { ids: [9, 1] }, 1), [1]);
  assert.deepStrictEqual(await sync(store, next, { ids: [9, 1] }, 1), [9]);
});

test('a refusal of the client counts as the one try, a client that went away does not', async () => {
  const store = await new MatchStore(null).use(null);
  await sync(store, db);
  assert.deepStrictEqual(await sync(store, next, { fail: 'error sending request for url' }), [2, 1]);
  assert.deepStrictEqual(await sync(store, next, { fail: 'LCU 404 /lol-match-history/v1/games/2' }), [2, 1]);
  assert.deepStrictEqual(await sync(store, next), []);
  assert.strictEqual(store.list()[0].players.length, 10);
});

test('a game only in the list is still wanted after a refusal', async () => {
  const store = await new MatchStore(null).use(null);
  await sync(store, db, { fail: 'LCU 500 /lol-match-history/v1/games/2' });
  assert.deepStrictEqual(await sync(store, db), [2, 1]);
});

test('a game of fewer than ten players is read once and keeps them', async () => {
  const store = await new MatchStore(null).use(null);
  assert.deepStrictEqual(await sync(store, db, { players: 2 }), [2, 1]);
  assert.deepStrictEqual(await sync(store, db, { players: 2 }), []);
  assert.deepStrictEqual(store.list().map((g: CompactGame) => g.players.length), [2, 2]);
});

test('a game opened by hand counts as read with that database', async () => {
  const store = await new MatchStore(null).use(null);
  store.upsert([compactGame(raw(1, 1), db)]);
  await matchDetail(client().lcu, db, store, 1);
  assert.deepStrictEqual(await sync(store, db, { ids: [1] }), []);
});
