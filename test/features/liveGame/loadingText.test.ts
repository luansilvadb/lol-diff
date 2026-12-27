// The loading screen's short texts.
import { test } from 'vitest';
import assert from 'node:assert';
import { lowerFirst, rankName } from '../../../src/features/liveGame/loadingText.ts';
import pt from '../../../src/lang/pt-BR.json';

const say = (key: string) => (pt as Record<string, string>)[key] ?? key;

test('a name inside a sentence starts small', () => {
  assert.strictEqual(lowerFirst('Pick-offs'), 'pick-offs');
});

test('rank names', () => {
  assert.strictEqual(rankName(null, say), '');
  assert.strictEqual(rankName({ tier: null, division: null, wins: 0, losses: 0 }, say), say('rank.unranked'));
  assert.strictEqual(rankName({ tier: 'EMERALD', division: 'III', wins: 1, losses: 1 }, say), `${say('rank.EMERALD')} III`);
});
