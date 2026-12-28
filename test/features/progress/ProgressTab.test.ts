// The tab as it is drawn: what it says without a measurement, with one and with two, and when
// Settings offers it at all.
import { createElement, Fragment } from 'react';
import { test } from 'vitest';
import assert from 'node:assert';
import type { ProgressReading } from '../../../src/core/data/types.ts';
import { ProgressStamp, ProgressTab } from '../../../src/features/progress/index.ts';
import type { Filter } from '../../../src/features/progress/standings.ts';
import { SettingsView } from '../../../src/features/settings/index.ts';
import { BEFORE, LATEST, lane, reading } from './readings.ts';
import { base, draw, words } from './screen.ts';

const POOL = { MIDDLE: ['Annie'], SUPPORT: ['Annie'] };
const tab = (readings: ProgressReading[] | null, lang?: string, filter?: Filter, pool = {}) =>
  draw(base(readings), createElement(ProgressTab, { pool }), { lang, filter });
const cells = (html: string) => [...html.matchAll(/class="pr-cell (\w+)" aria-pressed="(\w+)" aria-label="([^"]*)"/g)].map((m) => `${m[1]} ${m[3]}`);

test('a base without a measurement opens the tab and says so, without a number', () => {
  for (const readings of [null, []]) {
    assert.strictEqual(words(tab(readings)), 'A medição ainda não chegou Ela vem com uma das próximas atualizações dos dados do jogo.');
    assert.strictEqual(draw(base(readings), createElement(ProgressStamp)), '');
  }
  assert.match(words(draw(null, createElement(ProgressTab, { pool: {} }), { lang: 'en' })), /^The measurement has not arrived yet/);
});

test('the title counts who passes among all the champions of the base', () => {
  assert.match(words(tab([LATEST])), /^1 de 6 campeões já passou as builds humanas Confiança: o quanto dá para confiar que a build do motor é melhor que a da maioria\. 1 passou 2 ainda não 3 sendo medidos Todos/);
  assert.match(words(tab([LATEST], 'en')), /^1 of 6 champions has already passed human builds Confidence: how much you can trust that the engine build is better than most\. 1 passed 2 not yet 3 being measured All /);
  assert.match(words(tab([reading('2027-01-01', {})])), /^0 de 6 campeões já passaram/);
});

test('each portrait says in words where the champion stands', () => {
  assert.deepStrictEqual(cells(tab([LATEST])), [
    'passes Annie: 99% de confiança', 'ties Olaf: Empate', 'loses Zac: 1% de confiança',
    'measuring Jinx: Sendo medido', 'measuring Vi: Sendo medido', 'measuring Zoé: Sendo medido',
  ]);
});

test('by lane and in the pool the portrait names the lane it speaks of', () => {
  assert.deepStrictEqual(cells(tab([LATEST], 'pt-BR', 'SUPPORT')), ['loses Annie, Suporte: 1% de confiança']);
  assert.deepStrictEqual(cells(tab([LATEST], 'pt-BR', 'pool', POOL)), ['passes Annie, Meio: 99% de confiança', 'loses Annie, Suporte: 1% de confiança']);
  assert.match(words(tab([LATEST], 'pt-BR', 'pool')), /Seu pool está vazio\./);
});

test('what changed needs two readings', () => {
  assert.doesNotMatch(words(tab([LATEST])), /O que mudou/);
  assert.match(words(tab([BEFORE, LATEST])), /O que mudou Annie Empate → 99% Vi sendo medido de novo$/);
  assert.match(words(tab([LATEST, LATEST])), /O que mudou Nenhum resultado mudou\.$/);
});

test('only the ranks measured show confidence, a tie or that there is no answer yet', () => {
  assert.match(words(tab([LATEST])), /Por elo Esmeralda 99% Elo alto Empate/);
  const even = reading('2027-01-01', {}, { high: { wins: 0.2, margin: 0.79, matches: 4000 } });
  assert.match(words(tab([even])), /Por elo Elo alto Empate/);
  assert.match(words(tab([even], 'en')), /By rank High ranks Tie/);
  const wide = reading('2027-01-01', {}, { DIAMOND: { wins: 2, margin: 5, matches: 10 }, mystery: { wins: 9, margin: 1, matches: 10 } });
  assert.match(words(tab([wide])), /Por elo Diamante Sendo medido/);
});

test('without ranks or a second reading the album has the whole width', () => {
  const html = tab([reading('2027-01-01', { Olaf: { top: lane('ties', 0, 1) } })]);
  assert.match(html, /class="pr-board alone"/);
  assert.doesNotMatch(html, /Por elo|A simulação bate/);
});

test('the day is the one of the reading, whatever the time zone', () => {
  assert.strictEqual(words(draw(base([BEFORE, LATEST]), createElement(ProgressStamp))), 'Medido em 10/02/2027, patch 9.1');
  const ofFiles = { ...LATEST, patch: '16.24.1' };
  assert.strictEqual(words(draw(base([ofFiles]), createElement(ProgressStamp))), 'Medido em 10/02/2027, patch 26.24');
});

// What Settings draws of the file on this tab: the stamp of the header and the tab itself. Each
// value stands for the `readings` of a progress.json that is JSON of another shape.
const settings = (readings: unknown) => words(draw(base(readings as ProgressReading[]),
  createElement(Fragment, null, createElement(ProgressStamp), createElement(ProgressTab, { pool: {} }))));
const WRONG = { 'readings {}': {}, 'readings [{}]': [{}], 'readings [null]': [null], 'a reading without champions': [{ at: '2027-02-10', patch: '9.1' }] };

for (const [name, readings] of Object.entries(WRONG)) {
  test(`${name} draws Settings as a base without a measurement does`, () => {
    assert.strictEqual(settings(readings), settings(null));
  });
}

test('the readings that are right are shown beside those that are not', () => {
  assert.strictEqual(settings([null, BEFORE, {}, LATEST, { at: '2027-03-01', patch: '9.2' }]), settings([BEFORE, LATEST]));
});

const screen = (readings: ProgressReading[] | null, tab?: string) =>
  draw(readings === null ? null : base(readings), createElement(SettingsView, { version: '1.0.0' }), { tab });
const chips = (html: string) => words(html.match(/<div class="set-tabs".*?<\/div>/)![0]);

test('without a measurement Settings has no Progress tab, and with one it has', () => {
  for (const readings of [null, []]) assert.strictEqual(chips(screen(readings)), 'Seu jogo Widget Aplicativo Atualizações');
  assert.strictEqual(chips(screen([LATEST])), 'Seu jogo Widget Aplicativo Atualizações Progresso');
  assert.match(screen([LATEST], 'progress'), /class="pr-board/);
});

test('whoever was on a Progress tab that is no longer there opens the first', () => {
  for (const readings of [null, []]) {
    const html = screen(readings, 'progress');
    assert.match(html, /class="set-game"/);
    assert.doesNotMatch(words(html), /Progresso|A medição ainda não chegou/);
  }
});
