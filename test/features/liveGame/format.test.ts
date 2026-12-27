// How the in-game screen writes numbers, names and rune descriptions.
import { test } from 'vitest';
import assert from 'node:assert';
import { csPerMinute, firstParagraph, fmtDec, fmtNum, fmtRatio, fmtSigned, gameName, plainText, shortKda, stepStanding } from '../../../src/features/liveGame/format.ts';

test('numbers follow the language', () => {
  assert.strictEqual(fmtNum('pt-BR', 12345.6), '12.346');
  assert.strictEqual(fmtNum('en', 12345.6), '12,346');
  assert.strictEqual(fmtDec('pt-BR', 7), '7,0');
});

test('a lead and a gap carry their sign', () => {
  assert.strictEqual(fmtSigned('pt-BR', 1500), '+1.500');
  assert.strictEqual(fmtSigned('pt-BR', -3200), '−3.200');
  assert.strictEqual(fmtSigned('pt-BR', 0.2), '0');
});

test('KDA, its ratio and creep score per minute never divide by zero', () => {
  assert.strictEqual(shortKda({ kills: 3, deaths: 1, assists: 4 }), '3/1/4');
  assert.strictEqual(fmtRatio('pt-BR', { kills: 3, deaths: 0, assists: 1 }), '4,00');
  assert.strictEqual(csPerMinute(100, 600), 10);
  assert.strictEqual(csPerMinute(5, 0), 5);
});

test('boots the game does not sell yet are never affordable, whatever the gold', () => {
  const t = (key: string, params?: Record<string, unknown>) => (params ? `${key} ${String(params.n)}` : key);
  const said = (state: 'owned' | 'next' | 'later' | 'waiting', missing: number) => stepStanding(t, 'pt-BR', { state, missing });
  assert.deepStrictEqual([said('waiting', 0), said('waiting', 800)], ['live.afterFree', 'live.afterFree']);
  assert.deepStrictEqual([said('later', 0), said('next', 1200), said('owned', 0)], ['live.affordShort', 'live.missingN 1.200', 'live.bought']);
});

test('a player is named without the tag', () => {
  assert.strictEqual(gameName('Shuriken#BR1'), 'Shuriken');
});

test('descriptions lose their markup, and the first paragraph stops at the blank line', () => {
  const html = 'Cura <b>ao causar</b> dano.<br>Ainda a mesma.<br><br>Depois: outra.';
  assert.strictEqual(plainText(html), 'Cura ao causar dano. Ainda a mesma. Depois: outra.');
  assert.strictEqual(firstParagraph(html), 'Cura ao causar dano. Ainda a mesma.');
});
