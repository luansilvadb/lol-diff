// Who stands where: the counts, the lanes, the pool and the search.
import { test } from 'vitest';
import assert from 'node:assert';
import { countVerdicts, search, standings, type Filter, type Standing } from '../../../src/features/progress/standings.ts';
import { CHAMPIONS, LATEST, lane, reading } from './readings.ts';

const told = (list: Standing[]) => list.map((one) => `${one.id} ${one.role} ${one.verdict}`);
const shown = (filter: Filter, pool = {}) => told(standings(CHAMPIONS, LATEST, filter, pool));

test('everybody is there once, by the lane most of its matches are in, the best first', () => {
  assert.deepStrictEqual(shown('all'), [
    'Annie MIDDLE passes', 'Olaf TOP ties', 'Zac JUNGLE loses', 'Jinx BOTTOM measuring', 'Vi JUNGLE measuring', 'Zoe MIDDLE measuring',
  ]);
});

test('the counts add up to the champions of the base', () => {
  const count = countVerdicts(standings(CHAMPIONS, LATEST));
  assert.deepStrictEqual(count, { passes: 1, ties: 1, loses: 1, measuring: 3 });
  assert.strictEqual(Object.values(count).reduce((a, b) => a + b), CHAMPIONS.length);
});

test('a champion of several lanes is in each of them, with what was found there', () => {
  assert.deepStrictEqual(shown('MIDDLE'), ['Annie MIDDLE passes', 'Zoe MIDDLE measuring']);
  assert.deepStrictEqual(shown('SUPPORT'), ['Annie SUPPORT loses']);
  // A lane the base does not give him, but matches do.
  assert.deepStrictEqual(shown('JUNGLE'), ['Olaf JUNGLE ties', 'Zac JUNGLE loses', 'Vi JUNGLE measuring']);
  assert.deepStrictEqual(shown('TOP'), ['Olaf TOP ties']);
  assert.deepStrictEqual(shown('BOTTOM'), ['Jinx BOTTOM measuring']);
});

test('the pool has each champion in the lane it was put in, and nobody the base does not know', () => {
  assert.deepStrictEqual(shown('pool', { SUPPORT: ['Annie'], MIDDLE: ['Annie', 'Nobody'], TOP: [] }), ['Annie MIDDLE passes', 'Annie SUPPORT loses']);
  assert.deepStrictEqual(shown('pool', {}), []);
});

test('the search goes by name or id, without accents or case', () => {
  const list = standings(CHAMPIONS, LATEST);
  assert.deepStrictEqual(search(list, ' ZOE ').map((one) => one.name), ['Zoé']);
  assert.strictEqual(search(list, '').length, list.length);
  assert.deepStrictEqual(search(list, 'xyz'), []);
});

test('only a champion without a match anywhere is new', () => {
  const unseen = standings(CHAMPIONS, LATEST).filter((one) => one.unseen).map((one) => one.id);
  assert.deepStrictEqual(unseen, ['Zoe']);
});

test('those being measured go by how near they are to an answer', () => {
  const near = reading('2027-01-01', { Jinx: { bottom: lane('measuring', 0, 9) }, Vi: { jungle: lane('measuring', 0, 4) } });
  assert.deepStrictEqual(standings(CHAMPIONS, near).slice(0, 3).map((one) => one.id), ['Vi', 'Jinx', 'Annie']);
});
