// The post-game chart's data and geometry.
import { test } from 'vitest';
import assert from 'node:assert';
import { across, areaPath, goldViews, nearestIndex, zeroLine, type LeadPoint } from '../../../src/features/matchHistory/goldViews.ts';
import type { HistoryEntry } from '../../../src/core/history/types.ts';
import type { CompactGame, CompactPlayer } from '../../../src/core/matches/types.ts';
import { fixture } from '../../helpers.ts';

const me = fixture<CompactPlayer>({ pid: 6, team: 200, pos: 'MIDDLE', champ: 'Ahri' });
const rival = fixture<CompactPlayer>({ pid: 1, team: 100, pos: 'MIDDLE', champ: 'Zed' });
const game = fixture<CompactGame>({ players: [me, rival], gold: { teams: [[0, 2500, 2500], [1, 3000, 3600]], players: { 6: [500, 900], 1: [500, 700] } } });
const record = fixture<HistoryEntry>({ gold: [[5, 1000, 800], [6, 1200, 1500]] });

test('each lead is from the player\'s side', () => {
  const views = goldViews(game, me, record);
  assert.deepStrictEqual(views.items, [[5, 200], [6, -300]]);
  assert.deepStrictEqual(views.team, [[0, 0], [1, 600]]);
  assert.deepStrictEqual(views.duel?.lead, [[0, 0], [1, 200]]);
  assert.deepStrictEqual(views.duel?.amounts[1], { mine: 900, theirs: 700 });
  assert.strictEqual(views.duel?.rival, 'Zed');
});

test('without data there is no view', () => {
  assert.deepStrictEqual(goldViews(null, null, null), { items: null, team: null, duel: null });
  assert.strictEqual(goldViews(null, null, fixture<HistoryEntry>({ gold: [[0, 500, 500]] })).items, null);
});

test('without a lane opponent there is no duel', () => {
  assert.strictEqual(goldViews({ ...game, players: [me] }, me, null).duel, null);
});

const points: LeadPoint[] = [[10, 0], [20, 100], [30, -100]];

test('the area runs across the chart, above and below the zero line', () => {
  assert.deepStrictEqual(points.map((_, i) => across(points, i)), [0, 0.5, 1]);
  assert.strictEqual(areaPath(points, 800, 100), 'M0 50 L0.0 50.0 L400.0 5.0 L800.0 95.0 L800 50z');
});

test('a match only one side led fills the chart', () => {
  assert.strictEqual(zeroLine([[0, 0], [1, 50]]), 1);
  assert.strictEqual(areaPath([[0, 0], [1, 50]], 100, 100), 'M0 100 L0.0 100.0 L100.0 10.0 L100 100z');
  assert.strictEqual(zeroLine([[0, 0], [1, -50]]), 0);
  assert.strictEqual(zeroLine([[0, 30], [1, -10]]), 0.75);
});

test('a flat match stays on the line', () => {
  assert.strictEqual(areaPath([[0, 0], [1, 0]], 100, 100), 'M0 50 L0.0 50.0 L100.0 50.0 L100 50z');
});

test('the mouse picks the closest moment', () => {
  assert.strictEqual(nearestIndex(points, 0.1), 0);
  assert.strictEqual(nearestIndex(points, 0.6), 1);
  assert.strictEqual(nearestIndex(points, 2), 2);
});
