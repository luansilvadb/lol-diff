// The player sheet card's lines as text.
import { test } from 'vitest';
import assert from 'node:assert';
import { rankText, riotId, sideText } from '../../../src/features/matchHistory/sheetCardText.ts';

const t = (key: string, params?: Record<string, unknown>) => (params ? `${key} ${Object.values(params).join(' ')}` : key);
const rank = { tier: null, wins: 0, losses: 0 };

test('the Riot ID once the account is known, else the name the match gave', () => {
  assert.strictEqual(riotId({ name: 'Name', tag: 'BR1' }, 'Match'), 'Name#BR1');
  assert.strictEqual(riotId({ name: 'Name', tag: '' }, 'Match'), 'Name');
  assert.strictEqual(riotId({ name: '', tag: 'BR1' }, 'Match'), 'Match');
  assert.strictEqual(riotId(null, ''), '');
});

test('side with role, or the role alone without a side', () => {
  assert.strictEqual(sideText('MIDDLE', true, t), 'draft.allies, role.middle');
  assert.strictEqual(sideText(null, false, t), 'player.enemy');
  assert.strictEqual(sideText('MIDDLE', null, t), 'role.MIDDLE');
  assert.strictEqual(sideText(null, null, t), '');
});

test('current rank, previous season, unranked or nothing', () => {
  assert.strictEqual(rankText({ ...rank, tier: 'GOLD', division: 'II' }, t), 'rank.GOLD II, rank.lp 0');
  assert.strictEqual(rankText({ ...rank, previous: { tier: 'SILVER', division: 'I' } }, t), 'history.unrankedBefore rank.SILVER I');
  assert.strictEqual(rankText(rank, t), 'rank.unranked');
  assert.strictEqual(rankText(null, t), null);
});
