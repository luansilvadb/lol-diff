// The series of the match's charts.
import { test } from 'vitest';
import assert from 'node:assert';
import { extremes, markedEvents, matchSeries } from '../../../src/features/liveGame/chartData.ts';
import type { FeedEvent } from '../../../src/core/live/types.ts';
import { fixture } from '../../helpers.ts';
import { player, playing } from './players.ts';

test('the current instant closes the series and later samples are dropped', () => {
  const game = playing({
    gameTime: 600,
    allies: [player('a', { itemGold: 3000 })],
    enemies: [player('b', { itemGold: 4000 })],
    objectives: { ally: { kills: 2 }, enemy: { kills: 1 } },
    timeline: [{ t: 30, ally: 500, enemy: 500, allyKills: 0, enemyKills: 0 }, { t: 600, ally: 1, enemy: 1, allyKills: 9, enemyKills: 9 }],
  });
  const series = matchSeries(game);
  assert.deepStrictEqual(series.t, [30, 600]);
  assert.deepStrictEqual(series.lead, [0, -1000]);
  assert.deepStrictEqual([series.allyKills, series.enemyKills], [[0, 2], [0, 1]]);
});

test('the extremes always include zero', () => {
  assert.deepStrictEqual(extremes([0, 400, -900, 100]), { max: 400, min: -900, maxAt: 1, minAt: 2 });
  assert.deepStrictEqual(extremes([10, 20]), { max: 20, min: 0, maxAt: 1, minAt: 0 });
});

test('only objectives inside the charted time are marked, oldest first', () => {
  const event = (t: number, type: string) => fixture<FeedEvent>({ t, type });
  const feed = [event(500, 'barons'), event(100, 'kill'), event(200, 'dragons'), event(900, 'dragons')];
  assert.deepStrictEqual(markedEvents(feed, 30, 600).map((e) => e.t), [200, 500]);
});
