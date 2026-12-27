import { test } from 'vitest';
import assert from 'node:assert';
import fs from 'node:fs';
import path from 'node:path';
import type { CounterPick, Reason } from '../../../src/core/recommendation/generatedTypes.ts';
import { cardLine, cardReasons, focusOf, hasLongName, headlineReasons, reasonDirection, shortKey } from '../../../src/features/champSelect/focus.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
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

test('without a measurement the want of matches is shown, however many points and weak ones there are', () => {
  const few = reason('few', 0);
  const strong = [reason('a', 9), reason('b', 8), reason('c', 5), reason('d', 4)];

  assert.deepStrictEqual(keys(headlineReasons([...strong, few])), ['a', 'b', 'c', 'few']);
  assert.deepStrictEqual(keys(headlineReasons([...strong, few, reason('f', -6)])), ['a', 'b', 'few', 'f']);
  assert.deepStrictEqual(keys(cardReasons([...strong, few, reason('f', -6)])), ['a', 'few']);
  assert.deepStrictEqual(keys(cardReasons([few, reason('f', -6)])), ['f', 'few']);
});

test('the history reason has a short form for each side', () => {
  assert.deepStrictEqual(
    [shortKey(reason('counter.history', 3)), shortKey(reason('counter.history', -3)), shortKey(reason('reason.laneAhead', 1))],
    ['draft.short.historyGood', 'draft.short.historyBad', 'draft.short.laneAhead'],
  );
});

test('a counter card says "but" only with something before it to set the weak point against', () => {
  const [pool, magic, few] = [reason('reason.inPool', 1), reason('reason.onlyMagic', -1), reason('reason.fewMatches', 0)];
  const lines = (lang: string) => [[pool, magic], [magic], [magic, few]].map((reasons) => cardLine(reasons, new Translator(lang).t));

  assert.deepStrictEqual(lines('pt-BR'), [
    'Do seu pool, mas deixa o time só com dano mágico',
    'Deixa o time só com dano mágico',
    'Deixa o time só com dano mágico, ainda sem partidas suficientes',
  ]);
  assert.deepStrictEqual(lines('en'), [
    'In your pool, but leaves the team with magic damage only',
    'Leaves the team with magic damage only',
    'Leaves the team with magic damage only, not enough matches yet',
  ]);
});

test('every reason of the engine has a short form in both languages', () => {
  for (const lang of ['pt-BR', 'en']) {
    const dictionary: Record<string, string> = JSON.parse(fs.readFileSync(path.join(import.meta.dirname, `../../../src/lang/${lang}.json`), 'utf8'));
    const missing = Object.keys(dictionary).filter((k) => k.startsWith('reason.') && !dictionary[shortKey({ key: k })]);

    assert.deepStrictEqual(missing, [], lang);
  }
});

test('only weighted reasons get an arrow, and the negative one points down', () => {
  assert.deepStrictEqual([reasonDirection(1), reasonDirection(-0.8), reasonDirection(0), reasonDirection(undefined)], [
    { symbol: '↑', key: 'draft.helps' }, { symbol: '↓', key: 'draft.hurts' }, null, null,
  ]);
});

test('only a name with a very long word needs smaller type', () => {
  assert.deepStrictEqual([hasLongName('Fiddlesticks'), hasLongName('Aurelion Sol'), hasLongName('Ahri')], [true, false, false]);
});
