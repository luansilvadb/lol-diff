// The player's record with a champion, from recorded matches.
import { test } from 'vitest';
import assert from 'node:assert';
import { recordOf } from '../../../src/features/matchHistory/historyModel.ts';
import type { HistoryEntry } from '../../../src/core/history/types.ts';
import { fixture } from '../../helpers.ts';

const history = fixture<HistoryEntry[]>([
  { championId: 'Ahri', opponentId: 'Zed', win: true },
  { championId: 'Ahri', opponentId: 'Zed', win: false },
  { championId: 'Ahri', opponentId: 'Syndra', win: true },
  { championId: 'Lux', opponentId: 'Zed', win: true },
]);

test('the record counts every game with the champion', () => {
  assert.deepStrictEqual(recordOf(history, 'Ahri'), { wins: 2, games: 3, vsWins: 0, vsGames: 0 });
});

test('against an opponent it also counts the games of that matchup', () => {
  assert.deepStrictEqual(recordOf(history, 'Ahri', 'Zed'), { wins: 2, games: 3, vsWins: 1, vsGames: 2 });
});

test('a champion without games has an empty record', () => {
  assert.deepStrictEqual(recordOf(history, 'Garen', 'Zed'), { wins: 0, games: 0, vsWins: 0, vsGames: 0 });
});
