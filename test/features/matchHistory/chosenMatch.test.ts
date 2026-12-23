// The match opened from a list.
import { test } from 'vitest';
import assert from 'node:assert';
import { findMatch, withoutRoles } from '../../../src/features/matchHistory/chosenMatch.ts';
import type { HistoryEntry } from '../../../src/core/history/types.ts';
import { fixture } from '../../helpers.ts';
import { game } from './rows.ts';

const record = (id: string) => fixture<HistoryEntry>({ id });

test('finds the listed game, the record, or both', () => {
  const games = [game(1), game(2)];
  const history = [record('2'), record('3')];
  assert.deepStrictEqual(findMatch('1', games, history), { game: games[0], record: null });
  assert.deepStrictEqual(findMatch('2', games, history), { game: games[1], record: history[0] });
  assert.deepStrictEqual(findMatch('3', games, history), { game: null, record: history[1] });
});

test('nothing chosen or a match that is gone', () => {
  assert.strictEqual(findMatch(null, [game(1)], []), null);
  assert.strictEqual(findMatch('9', [game(1)], [record('2')]), null);
});

test('modes without roles lose the lanes the client reports; the Rift keeps them', () => {
  const lane = (type: string) => ({ ...game(1, { type }), players: game(1).players.map((p) => ({ ...p, pos: 'MIDDLE' as const })) });
  assert.ok(withoutRoles(lane('aram')).players.every((p) => p.pos === null));
  assert.ok(withoutRoles(lane('arena')).players.every((p) => p.pos === null));
  const rift = lane('flex');
  assert.strictEqual(withoutRoles(rift), rift);
});
