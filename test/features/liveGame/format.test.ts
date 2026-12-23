// How the in-game screen writes numbers, names and rune descriptions.
import { test } from 'vitest';
import assert from 'node:assert';
import { csPerMinute, firstParagraph, fmtDec, fmtNum, fmtRatio, fmtSigned, gameName, plainText, shortKda } from '../../../src/features/liveGame/format.ts';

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

test('a player is named without the tag', () => {
  assert.strictEqual(gameName('Shuriken#BR1'), 'Shuriken');
});

test('descriptions lose their markup, and the first paragraph stops at the blank line', () => {
  const html = 'Cura <b>ao causar</b> dano.<br>Ainda a mesma.<br><br>Depois: outra.';
  assert.strictEqual(plainText(html), 'Cura ao causar dano. Ainda a mesma. Depois: outra.');
  assert.strictEqual(firstParagraph(html), 'Cura ao causar dano. Ainda a mesma.');
});
