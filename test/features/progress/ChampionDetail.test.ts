// The numbers of one champion: each sentence says no more than its number does.
import { createElement } from 'react';
import { test } from 'vitest';
import assert from 'node:assert';
import type { ProgressLane, Role } from '../../../src/core/data/types.ts';
import { ChampionDetail } from '../../../src/features/progress/components/ChampionDetail.tsx';
import { standingIn } from '../../../src/features/progress/standings.ts';
import { BEFORE, CHAMPIONS, LATEST, lane, reading } from './readings.ts';
import { base, draw, words } from './screen.ts';

function detail(id: string, role: Role, readings = [BEFORE, LATEST], lang = 'pt-BR'): string {
  const champion = CHAMPIONS.find((one) => one.id === id)!;
  const one = standingIn(champion, readings[readings.length - 1], role);
  return draw(base(readings), createElement(ChampionDetail, { one, readings, onBack: () => {} }), { lang });
}
const olaf = (found: ProgressLane) => detail('Olaf', 'TOP', [reading('2027-01-01', { Olaf: { top: found } })]);

test('who passes has the wins, the margin, the readings and the matches', () => {
  const html = detail('Annie', 'MIDDLE');
  assert.match(words(html), /^Todos os campeões Annie Meio Pronto para usar \+2,3 Em 100 partidas, quem monta como o motor vence 2,3 a mais\. perde builds humanas passa Evolução primeira medição agora Partidas 9\.000$/);
  assert.match(html, /role="img" aria-label="Entre \+1,2 e \+3,4 vitórias em 100 partidas"/);
  assert.match(html, /role="img" aria-label="10\/01\/2027: \+0,9; 10\/02\/2027: \+2,3"/);
  assert.match(html, /class="pr-figure disp passes"/);
});

test('who loses wins fewer', () => {
  assert.match(words(detail('Annie', 'SUPPORT')), /Annie Suporte Espere melhorias −3,2 Em 100 partidas, quem monta como o motor vence 3,2 a menos\./);
  assert.match(words(detail('Annie', 'SUPPORT', [LATEST], 'en')), /Wait for improvements −3\.2 In 100 matches, building like the engine wins 3\.2 fewer\./);
});

test('a tie is called a tie, and so is a pass whose margin crosses zero', () => {
  for (const found of [lane('ties', 0.4, 0.9), lane('passes', 0.4, 0.9)]) {
    const html = olaf(found);
    assert.match(words(html), /Vale o mesmo que as builds de sempre \+0,4 Empate: a diferença ainda cabe na margem de erro\./);
    assert.doesNotMatch(html, /passes/);
  }
});

test('a good number held back by the runes or the items is no win', () => {
  const html = olaf(lane('loses', 2, 1));
  assert.match(words(html), /Espere melhorias \+2,0 Runas e itens contam juntos, e uma das duas partes ainda não passa\./);
  assert.doesNotMatch(html, /passes/);
});

test('what nobody has tried has no number at all', () => {
  const html = detail('Vi', 'JUNGLE');
  assert.match(words(html), /Vi Selva Sendo medido Ainda medindo O motor sugere algo que quase ninguém testou\. Partidas 9\.000$/);
  assert.doesNotMatch(html, /Evolução|passes|pr-track/);
});

test('while matches are missing it says how many, and never that it is done', () => {
  assert.match(words(detail('Jinx', 'BOTTOM')), /Jinx Atirador Sendo medido 25% Faltam cerca de 1\.500 partidas para sair o resultado\. Partidas 500 de cerca de 2\.000$/);
  assert.match(words(olaf(lane('measuring', 0, 3.001, 100_000))), /99% Faltam cerca de 100 partidas/);
  // Enough matches, and yet not enough of them with what the engine says.
  assert.match(words(olaf(lane('measuring', 1, 2, 5000))), /Ainda medindo Ainda faltam partidas para sair o resultado\. Partidas 5\.000$/);
});

test('a champion nobody has met yet is new', () => {
  assert.match(words(detail('Zoe', 'MIDDLE')), /Zoé Meio Campeão novo 0% A medição começa com as primeiras partidas dele\. Partidas 0$/);
});

test('the first reading is a point, and one without an answer is left out of the line', () => {
  assert.match(words(detail('Annie', 'MIDDLE', [LATEST])), /Evolução primeira medição Partidas/);
  const unsure = reading('2027-01-20', { Annie: { middle: lane('measuring', 9, 12) } });
  const html = detail('Annie', 'MIDDLE', [BEFORE, unsure, LATEST]);
  assert.match(html, /aria-label="10\/01\/2027: \+0,9; 10\/02\/2027: \+2,3"/);
  assert.match(html, /points="12,[\d.]+ 348,[\d.]+"/);
});
