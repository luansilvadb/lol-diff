// Ordering and totals of the teams table.
import { test } from 'vitest';
import assert from 'node:assert';
import { sortPlayers, teamTotals } from '../../../src/features/liveGame/teamSort.ts';
import { player } from './players.ts';

const team = [
  player('sup', { position: 'SUPPORT', itemGold: 3000, scores: { kills: 0, deaths: 0, assists: 9, creepScore: 12 } }),
  player('top', { position: 'TOP', itemGold: 9000, scores: { kills: 4, deaths: 4, assists: 0, creepScore: 150 } }),
  player('mid', { position: 'MIDDLE', itemGold: 7000, scores: { kills: 5, deaths: 1, assists: 1, creepScore: 180 } }),
];
const order = (sort: Parameters<typeof sortPlayers>[1]) => sortPlayers(team, sort).map((p) => p.name);

test('each column sorts from the most to the least, and role follows the lanes', () => {
  assert.deepStrictEqual(order('role'), ['top', 'mid', 'sup']);
  assert.deepStrictEqual(order('gold'), ['top', 'mid', 'sup']);
  assert.deepStrictEqual(order('cs'), ['mid', 'top', 'sup']);
  assert.deepStrictEqual(order('kda'), ['sup', 'mid', 'top']);
});

test('sorting leaves the list given untouched', () => {
  sortPlayers(team, 'cs');
  assert.deepStrictEqual(team.map((p) => p.name), ['sup', 'top', 'mid']);
});

test('totals add up the team', () => {
  assert.deepStrictEqual(teamTotals(team), { kills: 9, deaths: 5, assists: 10, creepScore: 342, itemGold: 19000 });
});
