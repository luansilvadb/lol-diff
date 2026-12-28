// One champion shows confidence alone, or what still has to be measured.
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

test('a pass shows confidence, its line, its history and matches', () => {
  const html = detail('Annie', 'MIDDLE');
  assert.match(words(html), /^Todos os campeões Annie Meio 99% de confiança Evolução Empate → 99% Partidas 9\.000$/);
  assert.match(html, /aria-label="10\/01\/2027: Empate; 10\/02\/2027: 99%"/);
  assert.match(html, /class="pr-confidence-bar passes"/);
  assert.doesNotMatch(words(html), /Pronto para usar|vitórias|margem|\+|−/);
});

test('an answer that is not a pass has no gold and stays below 98', () => {
  const html = detail('Annie', 'SUPPORT', [LATEST]);
  assert.match(words(html), /Annie Suporte 1% de confiança/);
  assert.match(html, /class="pr-confidence-bar loses"/);
  assert.doesNotMatch(html, /passes/);
});

test('a tie is said in its word, without a number that would read as ahead', () => {
  const html = olaf(lane('ties', 0.4, 0.9));
  assert.match(words(html), /Olaf Topo Empate Partidas/);
  assert.match(html, /class="pr-confidence-bar ties"/);
  assert.doesNotMatch(words(html), /Vale o mesmo|builds humanas|margem|\+/);
});

test('measuring and untried lanes have words, a short reason and no number line', () => {
  const missing = words(detail('Jinx', 'BOTTOM'));
  assert.match(missing, /Jinx Atirador Sendo medido Faltam cerca de 1\.500 partidas para sair o resultado\. Partidas 500$/);
  const untried = words(detail('Vi', 'JUNGLE'));
  assert.match(untried, /Vi Selva Sendo medido O motor sugere algo que quase ninguém testou\. Partidas 9\.000$/);
  assert.doesNotMatch(detail('Vi', 'JUNGLE'), /pr-evolution/);
});

test('a new champion says when measurement starts and shows no empty track', () => {
  const html = detail('Zoe', 'MIDDLE');
  assert.match(words(html), /Zoé Meio Sendo medido A medição começa com as primeiras partidas dele\. Partidas 0$/);
  assert.doesNotMatch(words(html), /0%|Evolução/);
  assert.match(html, /class="pr-confidence-bar measuring"/);
});

test('runic figures contribute to confidence and are kept in compact history', () => {
  const old = reading('2027-01-10', {
    Annie: { middle: lane('passes', 0.5, 1, 8000, { runes_wins: 2, runes_margin: 1 }) },
  });
  const compact = {
    at: old.at,
    champions: { Annie: { middle: ['passes', 0.5, 1, 2, 1] } },
  } as unknown as typeof old;
  const html = detail('Annie', 'MIDDLE', [compact, LATEST]);
  assert.match(html, /10\/01\/2027: 99%; 10\/02\/2027: 99%/);
});

test('a single reading has no line to draw', () => {
  const html = detail('Annie', 'MIDDLE', [LATEST]);
  assert.match(words(html), /Annie Meio 99% de confiança Partidas/);
  assert.doesNotMatch(html, /pr-evolution/);
});

test('the detail uses confidence wording in English too', () => {
  const passed = words(detail('Annie', 'MIDDLE', [BEFORE, LATEST], 'en'));
  assert.match(passed, /Annie Mid 99% confidence Over time Tie → 99% Matches 9,000$/);
  const measured = words(detail('Zoe', 'MIDDLE', [LATEST], 'en'));
  assert.match(measured, /Zoé Mid Being measured It will be measured from its first matches on\. Matches 0$/);
  assert.doesNotMatch(measured, /0%|Over time/);
});
