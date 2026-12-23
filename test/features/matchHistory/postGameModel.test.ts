// The finished match as the post-game screen draws it.
import { test } from 'vitest';
import assert from 'node:assert';
import { fromGame, fromRecord, postGame } from '../../../src/features/matchHistory/postGameModel.ts';
import type { HistoryEntry } from '../../../src/core/history/types.ts';
import type { CompactGame, CompactPlayer } from '../../../src/core/matches/types.ts';
import { fixture } from '../../helpers.ts';

const player = (pid: number, team: number, pos: string, champ: string) =>
  fixture<CompactPlayer>({ pid, team, pos, champ, puuid: `p${pid}`, k: pid, d: 1, a: 2, cs: 100, gold: 9000, items: [1001], win: team === 200 });
const players = [player(1, 100, 'MIDDLE', 'Zed'), player(2, 200, 'MIDDLE', 'Ahri'), player(3, 200, 'TOP', 'Garen'), player(4, 100, 'TOP', 'Darius')];
const game = fixture<CompactGame>({
  id: 5, type: 'solo', full: true, duration: 1900, created: 1000, players,
  teams: [{ id: 100, kills: 3, dragons: 1, barons: 0, towers: 2 }, { id: 200, kills: 9, dragons: 3, barons: 1, towers: 8 }],
});
const record = fixture<HistoryEntry>({
  id: '5', date: '2026-05-01T19:00:00Z', queueId: 420, championId: 'Ahri', role: 'MIDDLE', duration: 1900, win: true, cs: 210,
  kda: { kills: 6, deaths: 3, assists: 2 }, items: [3020],
  allies: [{ championId: 'Garen', position: 'TOP' }],
  enemies: [{ championId: 'Darius', position: 'TOP', items: [] }, { championId: 'Zed', position: 'MIDDLE', items: [3142] }],
});

test('the player\'s team comes first, in lane order, with the lane opponent', () => {
  const m = fromGame(game, players[1]);
  assert.deepStrictEqual(m.teams.map((t) => t.players.map((p) => p.champ)), [['Garen', 'Ahri'], ['Darius', 'Zed']]);
  assert.strictEqual(m.me?.champ, 'Ahri');
  assert.strictEqual(m.opponent?.champ, 'Zed');
  assert.strictEqual(m.win, true);
  assert.strictEqual(m.remake, false);
  assert.deepStrictEqual(m.teams[0].objectives, { kills: 9, dragons: 3, barons: 1, towers: 8 });
});

test('a list-only game has no objectives to tell', () => {
  assert.strictEqual(fromGame({ ...game, full: false }, players[1]).teams[0].objectives, null);
});

test('the record knows the player\'s figures and the others\' champions', () => {
  const m = fromRecord(record);
  assert.strictEqual(m.queue, 'solo');
  assert.deepStrictEqual(m.me?.kda, { k: 6, d: 3, a: 2 });
  assert.strictEqual(m.me?.gold, null);
  assert.strictEqual(m.opponent?.champ, 'Zed');
  assert.deepStrictEqual(m.opponent?.items, [3142]);
  assert.strictEqual(m.opponent?.kda, null);
  assert.strictEqual(m.teams[1].objectives, null);
});

test('a recorded remake is one', () => {
  assert.strictEqual(fromRecord({ ...record, duration: 200 }).remake, true);
});

test('the client\'s full game wins over the record', () => {
  const m = postGame({ game, player: players[1], record });
  assert.strictEqual(m?.opponent?.kda?.k, 1);
});

test('until the details arrive, the record keeps everyone and the client fills in the player', () => {
  const listed = { ...game, full: false, players: [players[1]] };
  const m = postGame({ game: listed, player: players[1], record });
  assert.deepStrictEqual(m?.teams.map((t) => t.players.length), [2, 2]);
  assert.strictEqual(m?.me?.gold, 9000);
  assert.strictEqual(m?.opponent?.champ, 'Zed');
});

test('with neither there is no match', () => {
  assert.strictEqual(postGame({ game: null, player: null, record: null }), null);
  assert.strictEqual(postGame({ game: null, player: null, record })?.me?.champ, 'Ahri');
});
