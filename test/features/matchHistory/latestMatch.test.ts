// The match the post-game screen shows, from the client and from the app's record.
import { test } from 'vitest';
import assert from 'node:assert';
import { latestMatch } from '../../../src/features/matchHistory/latestMatch.ts';
import type { HistoryEntry } from '../../../src/core/history/types.ts';
import type { CompactGame } from '../../../src/core/matches/types.ts';
import { fixture } from '../../helpers.ts';

const NOW = Date.parse('2026-05-01T20:00:00Z');
const minutesAgo = (m: number) => NOW - m * 60_000;
const game = (id: number, created: number, duration = 1800) =>
  fixture<CompactGame>({ id, created, duration, players: [{ puuid: 'me' }, { puuid: 'other' }] });
const recorded = (id: string, start: number, duration = 1800) =>
  fixture<HistoryEntry>({ id, date: new Date(start).toISOString(), duration });
// What the app knows of a match that ended just now.
const ended = (gameId: string | null, recordId: string | null = null) => ({ gameId, recordId, unlisted: false, at: NOW });

test('the newest game of the account, whatever the order of the list', () => {
  const games = [game(1, minutesAgo(300)), game(2, minutesAgo(100))];
  const latest = latestMatch(games, [], 'me', 'Lobby', NOW);
  assert.strictEqual(latest.game?.id, 2);
  assert.strictEqual(latest.player?.puuid, 'me');
  assert.strictEqual(latest.record, null);
  assert.strictEqual(latest.pending, false);
});

test('without games there is nothing to show', () => {
  assert.deepStrictEqual(latestMatch([], [], 'me', 'None', NOW), { game: null, player: null, record: null, pending: false });
});

test('games the account did not play are skipped', () => {
  assert.strictEqual(latestMatch([game(1, minutesAgo(60))], [], 'someone else', 'None', NOW).game, null);
});

test('a recorded match the client has not listed yet is shown, with the rest pending', () => {
  const record = recorded('2', minutesAgo(33));
  const latest = latestMatch([game(1, minutesAgo(300))], [record], 'me', 'Lobby', NOW);
  assert.deepStrictEqual(latest, { game: null, player: null, record, pending: true });
});

test('the listed game is recognised by id or by its start time, and brings its record', () => {
  const games = [game(7, minutesAgo(40))];
  const byId = latestMatch(games, [recorded('7', minutesAgo(38))], 'me', 'Lobby', NOW);
  assert.strictEqual(byId.pending, false);
  assert.strictEqual(byId.record?.id, '7');
  // Recorded without the game id: the app's start is a few minutes after the client's.
  const byStart = latestMatch(games, [recorded('2026-05-01T19:22', minutesAgo(36))], 'me', 'Lobby', NOW);
  assert.strictEqual(byStart.game?.id, 7);
  assert.strictEqual(byStart.record?.id, '2026-05-01T19:22');
});

test('the record of an earlier match is not attached to a newer one', () => {
  const latest = latestMatch([game(2, minutesAgo(40))], [recorded('1', minutesAgo(300))], 'me', 'Lobby', NOW);
  assert.strictEqual(latest.game?.id, 2);
  assert.strictEqual(latest.record, null);
});

test('a recorded match the client never lists is shown from the record alone', () => {
  const record = recorded('2', minutesAgo(200));
  const latest = latestMatch([game(1, minutesAgo(600))], [record], 'me', 'None', NOW);
  assert.deepStrictEqual(latest, { game: null, player: null, record, pending: false });
});

test('right after a match the previous game is not passed off as the last one', () => {
  const games = [game(1, minutesAgo(90))];
  assert.strictEqual(latestMatch(games, [], 'me', 'EndOfGame', NOW).pending, true);
  assert.strictEqual(latestMatch([game(2, minutesAgo(32))], [], 'me', 'EndOfGame', NOW).pending, false);
});

const nothing = { game: null, player: null, record: null, pending: true };

test('while a match is ending, no earlier one stands in for it', () => {
  // However short the gap: a remake can end minutes before the next match does.
  for (const ago of [200, 33]) {
    const games = [game(1, minutesAgo(ago))];
    const history = [recorded('1', minutesAgo(ago - 2))];
    for (const phase of ['WaitingForStats', 'PreEndOfGame', 'EndOfGame']) {
      assert.deepStrictEqual(latestMatch(games, history, 'me', phase, NOW, ended('2')), nothing, `${phase}, ${ago} min`);
    }
  }
});

test('nor before the app has told which match ended', () => {
  const games = [game(1, minutesAgo(200))];
  const history = [recorded('1', minutesAgo(198))];
  for (const phase of ['WaitingForStats', 'PreEndOfGame', 'EndOfGame']) {
    assert.deepStrictEqual(latestMatch(games, history, 'me', phase, NOW), nothing, phase);
  }
});

test('the wait goes on after the end-of-game screen, until the match arrives', () => {
  const games = [game(1, minutesAgo(200))];
  assert.deepStrictEqual(latestMatch(games, [], 'me', 'Lobby', NOW + 60_000, ended('2')), nothing);
});

test('the app record of the ended match is shown while the client has not listed it', () => {
  const record = recorded('2', minutesAgo(33));
  const latest = latestMatch([game(1, minutesAgo(200))], [record], 'me', 'EndOfGame', NOW, ended('2', 'other-id'));
  assert.deepStrictEqual(latest, { game: null, player: null, record, pending: true });
  // Without the end-of-game figures the record goes by its own id.
  const own = recorded(String(minutesAgo(33)), minutesAgo(33));
  assert.strictEqual(latestMatch([], [own], 'me', 'EndOfGame', NOW, ended('2', own.id)).record, own);
});

test('the ended match is shown as soon as the client lists it', () => {
  const games = [game(2, minutesAgo(33)), game(1, minutesAgo(200))];
  const latest = latestMatch(games, [recorded('2', minutesAgo(31))], 'me', 'EndOfGame', NOW, ended('2', '2'));
  assert.strictEqual(latest.game?.id, 2);
  assert.strictEqual(latest.record?.id, '2');
  assert.strictEqual(latest.pending, false);
  // The client did not say the id and the app did not follow it: the game that ended with it.
  assert.strictEqual(latestMatch(games, [], 'me', 'EndOfGame', NOW, ended(null)).game?.id, 2);
  assert.strictEqual(latestMatch([game(1, minutesAgo(200))], [], 'me', 'EndOfGame', NOW, ended(null)).pending, true);
});

test('long after the wait, or with a newer game played elsewhere, the latest is shown as usual', () => {
  const old = [game(1, minutesAgo(200))];
  assert.strictEqual(latestMatch(old, [], 'me', 'Lobby', NOW + 31 * 60_000, ended('2')).game?.id, 1);
  const newer = [game(3, minutesAgo(-30)), game(2, minutesAgo(33))];
  assert.strictEqual(latestMatch(newer, [], 'me', 'Lobby', NOW + 70 * 60_000, ended('2')).game?.id, 3);
});

test('a match no history keeps says so for a while, instead of showing another', () => {
  const games = [game(1, minutesAgo(200))];
  const practice = { ...ended('2'), unlisted: true };
  assert.deepStrictEqual(latestMatch(games, [], 'me', 'Lobby', NOW, practice), { game: null, player: null, record: null, pending: false, noSummary: true });
  assert.strictEqual(latestMatch(games, [], 'me', 'Lobby', NOW + 6 * 60_000, practice).game?.id, 1);
});

test('a remake is not mixed with the match that follows it minutes later', () => {
  const remake = game(3100000001, minutesAgo(38), 200);
  for (const id of ['3100000002', String(minutesAgo(31))]) {
    const next = recorded(id, minutesAgo(31));
    const before = latestMatch([remake], [next], 'me', 'Lobby', NOW);
    assert.deepStrictEqual(before, { game: null, player: null, record: next, pending: true }, id);
    const after = latestMatch([game(3100000002, minutesAgo(33)), remake], [next], 'me', 'Lobby', NOW);
    assert.strictEqual(after.game?.id, 3100000002);
    assert.strictEqual(after.record, next);
  }
});

test('a record without the game id also has to match the champion', () => {
  const played = fixture<CompactGame>({ id: 3100000001, created: minutesAgo(38), duration: 1800, players: [{ puuid: 'me', champ: 'Ahri' }] });
  const of = (championId: string) => fixture<HistoryEntry>({ ...recorded(String(minutesAgo(36)), minutesAgo(36)), championId });
  assert.ok(latestMatch([played], [of('Ahri')], 'me', 'Lobby', NOW).record);
  assert.strictEqual(latestMatch([played], [of('Zed')], 'me', 'Lobby', NOW).game, null);
});
