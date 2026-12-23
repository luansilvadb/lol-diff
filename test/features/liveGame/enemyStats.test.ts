// What an enemy's items add up to and what that asks of the player.
import { test } from 'vitest';
import assert from 'node:assert';
import { enemyTips, itemStats, statSummary } from '../../../src/features/liveGame/enemyStats.ts';
import { GameData } from '../../../src/features/database/index.ts';
import { fixture } from '../../helpers.ts';
import { playing } from './players.ts';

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

test('the tips depend on what the player deals', () => {
  const data = fixture<GameData>({ champ: (id: string) => ({ damageType: id === 'Ahri' ? 'AP' : 'AD' }) });
  const mage = playing({ me: { championId: 'Ahri' } });
  const marksman = playing({ me: { championId: 'Jinx' } });
  assert.deepStrictEqual(enemyTips(data, { armor: 80, mr: 60 }, mage), ['enemy.tipMr']);
  assert.deepStrictEqual(enemyTips(data, { armor: 80, mr: 60 }, marksman), ['enemy.tipArmor']);
  assert.deepStrictEqual(enemyTips(data, { lethality: 18, hp: 1500 }, mage), ['enemy.tipLethality', 'enemy.tipHp']);
});
