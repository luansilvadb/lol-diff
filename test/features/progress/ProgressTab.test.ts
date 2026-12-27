// The tab as it is drawn: what it says without a measurement, with one and with two.
import { createElement } from 'react';
import { test } from 'vitest';
import assert from 'node:assert';
import type { ProgressReading } from '../../../src/core/data/types.ts';
import { ProgressStamp, ProgressTab } from '../../../src/features/progress/index.ts';
import type { Filter } from '../../../src/features/progress/standings.ts';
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
  assert.match(words(tab([LATEST])), /^1 de 6 campeões já passa as builds humanas .* 1 passa 1 empata 1 ainda perde 3 sendo medidos Todos Topo Selva Meio Atirador Suporte Seu pool/);
  assert.match(words(tab([LATEST], 'en')), /^1 of 6 champions already beats human builds .* 1 passes 1 ties 1 still loses 3 being measured All /);
  assert.match(words(tab([reading('2027-01-01', {})])), /^0 de 6 campeões já passam/);
});

test('each portrait says in words where the champion stands', () => {
  assert.deepStrictEqual(cells(tab([LATEST])), [
    'passes Annie: Pronto para usar', 'ties Olaf: Vale o mesmo que as builds de sempre', 'loses Zac: Espere melhorias',
    'measuring Jinx: Sendo medido', 'measuring Vi: Sendo medido', 'measuring Zoé: Campeão novo',
  ]);
});

test('by lane and in the pool the portrait names the lane it speaks of', () => {
  assert.deepStrictEqual(cells(tab([LATEST], 'pt-BR', 'SUPPORT')), ['loses Annie, Suporte: Espere melhorias']);
  assert.deepStrictEqual(cells(tab([LATEST], 'pt-BR', 'pool', POOL)), ['passes Annie, Meio: Pronto para usar', 'loses Annie, Suporte: Espere melhorias']);
  assert.match(words(tab([LATEST], 'pt-BR', 'pool')), /Seu pool está vazio\./);
});

test('what changed needs two readings', () => {
  assert.doesNotMatch(words(tab([LATEST])), /O que mudou/);
  assert.match(words(tab([BEFORE, LATEST])), /O que mudou Annie empatava, agora passa \+1,4 Vi passava, agora volta a ser medido Zac ainda perde −0,5$/);
  assert.match(words(tab([LATEST, LATEST])), /O que mudou Nenhum resultado mudou\.$/);
});

test('the ranks have only what was measured, and a tie is written as one', () => {
  assert.match(words(tab([LATEST])), /Por elo vitórias a mais em 100 partidas humano motor Esmeralda \+1,4 Elo alto empate$/);
  const wide = reading('2027-01-01', {}, { DIAMOND: { wins: 2, margin: 5, matches: 10 }, mystery: { wins: 9, margin: 1, matches: 10 } });
  assert.match(words(tab([wide])), /motor Diamante medindo$/);
});

test('without ranks or a second reading the album has the whole width', () => {
  const html = tab([reading('2027-01-01', { Olaf: { top: lane('ties', 0, 1) } })]);
  assert.match(html, /class="pr-board alone"/);
  assert.doesNotMatch(html, /Por elo|A simulação bate/);
});

test('the day is the one of the reading, whatever the time zone', () => {
  assert.strictEqual(words(draw(base([BEFORE, LATEST]), createElement(ProgressStamp))), 'Medido em 10/02/2027, patch 9.1');
});
