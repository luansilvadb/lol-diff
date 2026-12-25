import { test } from 'vitest';
import assert from 'node:assert';
import type { LearningEntry } from '../../../src/core/history/types.ts';
import { recordFor } from '../../../src/features/database/record.ts';
import { fixture } from '../../helpers.ts';

const game = (championId: string, opponentId: string | null, win: boolean | null) => fixture<LearningEntry>({ championId, opponentId, win });
const games = [game('Ahri', 'Zed', true), game('Ahri', 'Zed', false), game('Ahri', 'Lux', true), game('Ahri', 'Zed', null), game('Zed', 'Ahri', true)];

test('counts the games with a result, and those against the opponent', () => {
  assert.deepStrictEqual(recordFor(games, 'Ahri', 'Zed'), { games: 3, wins: 2, vsGames: 2, vsWins: 1 });
});

test('without an opponent there is no record against one', () => {
  assert.deepStrictEqual(recordFor(games, 'Ahri'), { games: 3, wins: 2, vsGames: 0, vsWins: 0 });
});
