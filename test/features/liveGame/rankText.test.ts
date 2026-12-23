// A rank in two short lines and the season record.
import { test } from 'vitest';
import assert from 'node:assert';
import { rankText } from '../../../src/features/liveGame/rankText.ts';

const t = (key: string, params?: Record<string, unknown>) => (params ? `${key}${JSON.stringify(params)}` : key);

test('without a rank there is nothing to write', () => {
  assert.deepStrictEqual(rankText(t, null), { tier: '', detail: '', title: '' });
});

test('a placed player has league points and the record', () => {
  const rank = rankText(t, { tier: 'DIAMOND', division: 'II', lp: 19, wins: 6, losses: 4 });
  assert.strictEqual(rank.detail, 'rank.lp{"n":19}');
  assert.strictEqual(rank.title, 'rank.record{"wins":6,"losses":4} · rank.winrate{"pct":60,"games":10}');
});

test('an unplaced player is told by where they ended before', () => {
  const rank = rankText(t, { tier: null, wins: 0, losses: 0, previous: { tier: 'GOLD', division: 'II' } });
  assert.strictEqual(rank.detail, 'live.rankBefore{"rank":"rank.GOLD II"}');
  assert.strictEqual(rank.title, 'rank.previousHint');
  assert.deepStrictEqual(rankText(t, { tier: null, wins: 0, losses: 0 }).detail, '');
});
