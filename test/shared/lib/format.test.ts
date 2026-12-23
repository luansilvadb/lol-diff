// Number formats shared by the views.
import { test } from 'vitest';
import assert from 'node:assert';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { csPerMin, fmtFixed, fmtGold, fmtGoldDiff, kdaRatio } from '../../../src/shared/lib/format.ts';

test('a gold lead carries a plus, a deficit a minus and a tie no sign', () => {
  assert.strictEqual(fmtGoldDiff(450, 'en-GB'), '+450');
  assert.strictEqual(fmtGoldDiff(-450, 'en-GB'), '-450');
  assert.strictEqual(fmtGoldDiff(0, 'en-GB'), '0');
});

test('a gold difference in the thousands is shortened and keeps its sign', () => {
  assert.strictEqual(fmtGoldDiff(2340, 'en-GB'), '+2.3k');
  assert.strictEqual(fmtGoldDiff(-2000, 'en-GB'), '-2k');
});

test('CS per minute has one decimal', () => {
  assert.strictEqual(csPerMin(150, 1200, 'en-GB'), '7.5');
});

test('a game under a minute counts as one minute', () => {
  assert.strictEqual(csPerMin(6, 30, 'en-GB'), '6.0');
});

test('in Portuguese the decimals take a comma and keep their count', () => {
  assert.strictEqual(fmtGold(2340, 'pt-BR'), '2,3k');
  assert.strictEqual(fmtGold(2000, 'pt-BR'), '2k');
  assert.strictEqual(csPerMin(150, 1200, 'pt-BR'), '7,5');
  assert.strictEqual(kdaRatio(3, 2, 2, 'pt-BR'), '2,50');
  assert.strictEqual(kdaRatio(3, 2, 2, 'en-GB'), '2.50');
});

test('the thousands take the separator of the language', () => {
  assert.strictEqual(fmtFixed(2357.6, 'pt-BR', 0), '2.358');
  assert.strictEqual(fmtFixed(2357.6, 'en-GB', 0), '2,358');
});

test('a number given to a translation is written for the language, a string as it came', () => {
  const pt = new Translator('pt-BR').t;
  const en = new Translator('en').t;
  assert.strictEqual(pt('common.gold', { n: 1250 }), '1.250 de ouro');
  assert.strictEqual(en('common.gold', { n: 1250 }), en('common.gold', { n: '1,250' }));
  assert.strictEqual(pt('common.gold', { n: '1250' }), '1250 de ouro');
});
