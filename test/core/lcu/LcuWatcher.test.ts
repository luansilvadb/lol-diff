// Game mode gating, match roster with ranks and its merge into live data (needs `npm run fetch-data`).
import { test, vi } from 'vitest';
import assert from 'node:assert';
import { loadDatabase } from '../../helpers.ts';
import { LcuWatcher } from '../../../src/core/lcu/LcuWatcher.ts';
import { fakeLanes } from './fakeLanes.ts';

const db = loadDatabase();
const inferRoles = fakeLanes(db);
const session = (id, extra = {}) => ({ gameData: { queue: { id, gameMode: id === 450 ? 'ARAM' : 'CLASSIC' }, ...extra } });

// A custom game as the gameflow session reports it: no queue id, map and game mode on the queue.
const customSession = (mapId, gameMode) => ({ gameData: { isCustomGame: true, queue: { id: -1, mapId, gameMode } }, map: { id: mapId, gameMode } });

test('the watcher roster takes the role the player chooses in Draft later', () => {
  const sent = [];
  const watcher = new LcuWatcher({ inferRoles, getDb: () => null, getPuuid: () => 'me', send: (channel, payload) => sent.push([channel, payload]) });
  watcher.setRoster([{ puuid: 'me', championId: 'Ahri', team: 'ORDER', position: null, rank: null }]);

  watcher.setMyRole('JUNGLE');

  assert.strictEqual(watcher.roster[0].position, 'JUNGLE');
  assert.deepStrictEqual(sent.at(-1), ['lcu:roster', watcher.roster]);
});

test('the watcher draft keeps the chosen lane for the player, also after they change it', async () => {
  const sent = [];
  let emit = (_event) => {};
  const none = () => Promise.reject(new Error('not answered'));
  const lcu = { start() {}, onStatus() {}, onEvent(fn) { emit = fn; }, get: none, request: none };
  const watcher = new LcuWatcher({ inferRoles, lcu, getDb: () => db, send: (channel, payload) => sent.push([channel, payload]) });
  watcher.setMyRole('MIDDLE');
  const myTeam = [{ cellId: 0, championId: Number(db.byId.Annie.key) }, { cellId: 1, championId: 0 }];

  emit({ uri: '/lol-champ-select/v1/session', eventType: 'Update', data: { gameId: 1, localPlayerCellId: 1, myTeam, theirTeam: [], actions: [] } });
  await vi.waitFor(() => assert.ok(watcher.draft));

  assert.deepStrictEqual([watcher.draft.allyRoles[1], watcher.draft.allyRoles[0] !== 'MIDDLE'], ['MIDDLE', true]);

  await watcher.setMyRole('SUPPORT');

  assert.deepStrictEqual([watcher.draft.allyRoles[0], watcher.draft.allyRoles[1]], ['MIDDLE', 'SUPPORT']);
  assert.deepStrictEqual(sent.at(-1), ['lcu:draft', watcher.draft]);
});

test('a champion select seen before there was a database is read once one arrives', async () => {
  let current = null;
  let emit = (_event) => {};
  let status = (_status) => {};
  const champSelect = { gameId: 7, localPlayerCellId: 0, myTeam: [{ cellId: 0, championId: Number(db.byId.Annie.key) }], theirTeam: [], actions: [] };
  const lcu = {
    start() {}, onStatus(fn) { status = fn; }, onEvent(fn) { emit = fn; }, request: () => Promise.resolve(null),
    get: async (url) => {
      if (url === '/lol-champ-select/v1/session') return champSelect;
      throw new Error('404');
    },
  };
  const watcher = new LcuWatcher({ inferRoles, lcu, getDb: () => current, send: () => {} });
  status({ connected: true });
  emit({ uri: '/lol-champ-select/v1/session', eventType: 'Update', data: champSelect });
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.strictEqual(watcher.draft, null);

  current = db;
  await watcher.reread();

  assert.strictEqual(watcher.draft.myTeam[0].championId, 'Annie');
});
