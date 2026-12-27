// Number formats shared by the views.
import { test } from 'vitest';
import assert from 'node:assert';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { fmtFixed, fmtGold, fmtPatch, fmtSigned, fmtWinRate, kdaRatio, leadTone, rateFromOffset } from '../../../src/shared/lib/format.ts';

test('a gold amount in the thousands is shortened and a negative one keeps its sign', () => {
  assert.strictEqual(fmtGold(2340, 'en-GB'), '2.3k');
  assert.strictEqual(fmtGold(2000, 'en-GB'), '2k');
  assert.strictEqual(fmtGold(450, 'en-GB'), '450');
  assert.strictEqual(fmtGold(-450, 'en-GB'), '-450');
  assert.strictEqual(fmtGold(-2000, 'en-GB'), '-2k');
});

test('in Portuguese the decimals take a comma and keep their count', () => {
  assert.strictEqual(fmtGold(2340, 'pt-BR'), '2,3k');
  assert.strictEqual(fmtGold(2000, 'pt-BR'), '2k');
  assert.strictEqual(kdaRatio(3, 2, 2, 'pt-BR'), '2,50');
  assert.strictEqual(kdaRatio(3, 2, 2, 'en-GB'), '2.50');
});

test('a lead or a loss has its sign, and what rounds to nothing has none', () => {
  assert.deepStrictEqual([2.4, 0.4, -0.4, -1.2, -2.5].map((v) => fmtSigned(v, 'pt-BR')), ['+2', '0', '0', '−1', '−3']);
  assert.deepStrictEqual([fmtSigned(1.25, 'pt-BR', 1), fmtSigned(-0.7, 'en-GB', 1), fmtSigned(1250, 'pt-BR')], ['+1,3', '−0.7', '+1.250']);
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

test('a lead has the class of the side it favours', () => {
  assert.deepStrictEqual([300, 0, -1].map(leadTone), ['ahead', '', 'behind']);
});

test('a note is told as a win rate, and what was not measured has none', () => {
  assert.deepStrictEqual([fmtWinRate(4, 'en'), fmtWinRate(-1, 'en'), fmtWinRate(-0.8, 'pt-BR'), fmtWinRate(null, 'en')], ['54%', '49%', '49%', '—']);
});

test('a win rate stays within the readable percent range', () => {
  assert.deepStrictEqual([rateFromOffset(100), rateFromOffset(-100), rateFromOffset(0)], [99, 1, 50]);
});

test('the patch is the one the player knows, ten seasons ahead of the files from 15 on', () => {
  assert.deepStrictEqual(['16.24.1', '16.24', '17.1.1', '15.1.1', '16.21.123.4567'].map(fmtPatch), ['26.24', '26.24', '27.1', '25.1', '26.21']);
  assert.deepStrictEqual(['14.5.1', '9.1'].map(fmtPatch), ['14.5', '9.1']);
  assert.deepStrictEqual(['latest', '16', '16.24-beta', ''].map(fmtPatch), ['latest', '16', '16.24-beta', '']);
});
