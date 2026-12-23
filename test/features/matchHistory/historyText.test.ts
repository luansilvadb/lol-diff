// The figures and ranks of History and the player sheet as text.
import { test } from 'vitest';
import assert from 'node:assert';
import { headlineRank, matchName, oneDecimal, recordText, seasonText, tierName, traitParams, whole } from '../../../src/features/matchHistory/historyText.ts';

const t = (key: string, params?: Record<string, unknown>) => (params ? `${key}(${Object.values(params).join('|')})` : key);
const rank = { tier: 'EMERALD', division: 'III', lp: 54, wins: 3, losses: 1 };

test('figures in the locale, a dash when unknown', () => {
  assert.strictEqual(oneDecimal(3.25, 'pt-BR'), '3,3');
  assert.strictEqual(oneDecimal(7, 'en-GB'), '7.0');
  assert.strictEqual(oneDecimal(null, 'pt-BR'), '—');
  assert.strictEqual(whole(0.649), '65%');
  assert.strictEqual(whole(null), '—');
  assert.strictEqual(recordText(1, 7, t), 'history.winsOne(1), history.lossesMany(7)');
});

test('a tier with its division, and the season behind it', () => {
  assert.strictEqual(tierName(rank, t), 'rank.EMERALD III');
  assert.strictEqual(tierName({ tier: 'MASTER', division: 'NA' }, t), 'rank.MASTER');
  assert.strictEqual(seasonText(rank, t), 'rank.winrate(75|4)');
  assert.strictEqual(seasonText({ ...rank, wins: 0, losses: 0 }, t), null);
  assert.strictEqual(seasonText(null, t), null);
});

test('the head shows Solo/Duo, else Flex, else the last season, else no rank', () => {
  assert.deepStrictEqual(headlineRank({ solo: rank, flex: null }, t), { text: 'history.rankIn(rank.EMERALD III|queue.solo)', detail: 'rank.lp(54), rank.winrate(75|4)' });
  assert.strictEqual(headlineRank({ solo: { tier: null, wins: 0, losses: 0 }, flex: rank }, t).text, 'history.rankIn(rank.EMERALD III|queue.flex)');
  const previous = { tier: null, wins: 0, losses: 0, previous: { tier: 'GOLD', division: 'II' } };
  assert.strictEqual(headlineRank({ solo: previous, flex: null }, t).text, 'history.unrankedBefore(rank.GOLD II)');
  assert.deepStrictEqual(headlineRank(null, t), { text: 'rank.unranked', detail: null });
});

test('a trait figure is written for the locale, a champion id is kept', () => {
  assert.deepStrictEqual(traitParams(7.4, 'pt-BR'), { v: '7,4', champ: 7.4 });
  assert.deepStrictEqual(traitParams('Ahri', 'en-GB'), { v: 'Ahri', champ: 'Ahri' });
});

test('a match is named by its champions, or by the champion without a lane opponent', () => {
  const champName = (id: string) => `name of ${id}`;
  assert.strictEqual(matchName({ championId: 'Ahri', opponentId: 'Zed' }, t, champName), 'history.versus(Ahri|Zed)');
  assert.strictEqual(matchName({ championId: 'Ahri', opponentId: null }, t, champName), 'name of Ahri');
});
