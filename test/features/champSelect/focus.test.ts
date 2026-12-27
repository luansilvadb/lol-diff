import { test } from 'vitest';
import assert from 'node:assert';
import fs from 'node:fs';
import path from 'node:path';
import type { CounterPick, Reason } from '../../../src/core/recommendation/generatedTypes.ts';
import { cardReasons, focusOf, hasLongName, headlineReasons, scoreKey, shortKey } from '../../../src/features/champSelect/focus.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { fmtSigned } from '../../../src/shared/lib/format.ts';
import { fixture } from '../../helpers.ts';

const picks = (...ids: string[]) => fixture<CounterPick[]>(ids.map((id) => ({ id })));
const reason = (key: string, delta: number): Reason => ({ key, delta });
const keys = (list: Reason[]) => list.map((r) => r.key);

test('the focus is the own champion, else the clicked counter, else the first', () => {
  const list = picks('Zed', 'Lux');

  assert.deepStrictEqual([focusOf('Ahri', 'Lux', list), focusOf(null, 'Lux', list), focusOf(null, 'Yasuo', list), focusOf(null, null, [])], ['Ahri', 'Lux', 'Zed', null]);
});

test('a weak point outside the four strongest reasons takes the fourth place', () => {
  const reasons = [reason('a', 9), reason('b', 8), reason('c', 5), reason('d', 4), reason('e', 2), reason('f', -6)];

  assert.deepStrictEqual(keys(headlineReasons(reasons)), ['a', 'b', 'c', 'f']);
  assert.deepStrictEqual(keys(headlineReasons(reasons.slice(0, 5))), ['a', 'b', 'c', 'd']);
});

test('a counter card shows its best point and the worst weak one, or the next best', () => {
  assert.deepStrictEqual(keys(cardReasons([reason('a', 2), reason('b', 1.2), reason('c', -0.8), reason('d', -1.5)])), ['a', 'd']);
  assert.deepStrictEqual(keys(cardReasons([reason('a', 2), reason('b', 1.2), reason('c', -0.4)])), ['a', 'b']);
  assert.deepStrictEqual(cardReasons([]), []);
});

test('the card of a champion with too few matches says so, beside what is known of the player', () => {
  assert.deepStrictEqual(keys(cardReasons([reason('few', 0)])), ['few']);
  assert.deepStrictEqual(keys(cardReasons([reason('pool', 1), reason('mastery', 0.7), reason('few', 0)])), ['pool', 'few']);
});

test('the history reason has a short form for each side', () => {
  assert.deepStrictEqual(
    [shortKey(reason('counter.history', 3)), shortKey(reason('counter.history', -3)), shortKey(reason('reason.laneAhead', 1))],
    ['draft.short.historyGood', 'draft.short.historyBad', 'draft.short.laneAhead'],
  );
});

test('every reason of the engine has a short form in both languages', () => {
  for (const lang of ['pt-BR', 'en']) {
    const dictionary: Record<string, string> = JSON.parse(fs.readFileSync(path.join(import.meta.dirname, `../../../src/lang/${lang}.json`), 'utf8'));
    const missing = Object.keys(dictionary).filter((k) => k.startsWith('reason.') && !dictionary[shortKey({ key: k })]);

    assert.deepStrictEqual(missing, [], lang);
  }
});

// The number of a score and what is written beside it, as they are read together.
const read = (lang: string, enemy: string | null) => {
  const { t, locale } = new Translator(lang);
  return (score: number) => `${fmtSigned(score, locale)} ${t(scoreKey(score, enemy), { enemy })}`;
};

test('a score reads well with either sign, with one win and with none', () => {
  assert.deepStrictEqual([3.2, 1.4, 0.3, 0, -0.4, -0.6, -1, -1.5].map(read('pt-BR', 'Zed')), [
    '+3 vitórias em cada 100 partidas, contra Zed', '+1 vitória em cada 100 partidas, contra Zed',
    '0 vitórias em cada 100 partidas, contra Zed', '0 vitórias em cada 100 partidas, contra Zed', '0 vitórias em cada 100 partidas, contra Zed',
    '−1 vitória em cada 100 partidas, contra Zed', '−1 vitória em cada 100 partidas, contra Zed', '−2 vitórias em cada 100 partidas, contra Zed',
  ]);
  assert.deepStrictEqual([2, 1, 0, -1].map(read('pt-BR', null)), [
    '+2 vitórias em cada 100 partidas', '+1 vitória em cada 100 partidas', '0 vitórias em cada 100 partidas', '−1 vitória em cada 100 partidas',
  ]);
  assert.deepStrictEqual([1, -4].map(read('en', 'Zed')), ['+1 win in every 100 matches, against Zed', '−4 wins in every 100 matches, against Zed']);
  assert.deepStrictEqual([0, -1].map(read('en', null)), ['0 wins in every 100 matches', '−1 win in every 100 matches']);
});

test('only a name with a very long word needs smaller type', () => {
  assert.deepStrictEqual([hasLongName('Fiddlesticks'), hasLongName('Aurelion Sol'), hasLongName('Ahri')], [true, false, false]);
});
