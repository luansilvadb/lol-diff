// What an enemy's items add up to.
import { test } from 'vitest';
import assert from 'node:assert';
import { itemStats, statSummary } from '../../../src/features/liveGame/enemyStats.ts';
import { GameData } from '../../../src/features/database/index.ts';
import { fixture } from '../../helpers.ts';

const t = (key: string, params?: Record<string, unknown>) => {
  if (key === 'live.and') return `${params?.a} e ${params?.b}`;
  return params ? `${params.n}${key === 'live.statPct' ? '%' : ''} ${params.stat}` : key.replace('stat.', '');
};

test('the stats listed read as a sentence, percentages marked', () => {
  assert.strictEqual(statSummary(t, {}), '');
  assert.strictEqual(statSummary(t, { hp: 250 }), '250 hp');
  assert.strictEqual(statSummary(t, { hp: 250, ad: 115, crit: 25, msPct: 4 }), '115 ad, 25% crit e 250 hp');
});

test('the items of an enemy add up, consumables aside', () => {
  const data = fixture<GameData>({
    bought: (ids: number[]) => ids.filter((id) => id !== 2003),
    item: (id: number) => ({ features: { stats: id === 1 ? { ad: 55, lethality: 18 } : { ad: 10 } } }),
  });
  assert.deepStrictEqual(itemStats(data, [1, 2, 2003]), { ad: 65, lethality: 18 });
});
