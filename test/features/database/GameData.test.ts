// Which of the items a player holds are part of their build.
import { test } from 'vitest';
import assert from 'node:assert';
import { GameData } from '../../../src/features/database/GameData.ts';
import type { Db, DbTexts, Force, ProgressReading } from '../../../src/core/data/types.ts';
import { fixture } from '../../helpers.ts';

const item = (id: number, category: string) => ({ id, nameEn: `Item ${id}`, category });

const data = new GameData(
  fixture<Db>({
    meta: null,
    champions: [],
    items: [item(1, 'legendary'), item(2, 'consumable'), item(3, 'trinket'), item(4, 'boots')],
    runes: { trees: [], shards: [] },
    summoners: [],
  }),
  fixture<DbTexts>({ champions: {}, items: {}, runes: {}, summoners: {} }),
  (rel) => rel,
);

test('bought drops consumables, trinkets and unknown ids, keeping order and repeats', () => {
  assert.deepStrictEqual(data.bought([4, 2, 1, 999, 3, 1]), [4, 1, 1]);
});

test('an item takes its effects from the texts of the language, without the source defects', () => {
  const texts = { 1: { name: 'Um', plaintext: '', description: '', effects: [{ name: 'A', text: 'Lasts 25000 seconds.' }] } };
  const db = fixture<Db>({ meta: null, champions: [], items: [item(1, 'legendary'), item(2, 'legendary')], runes: { trees: [], shards: [] }, summoners: [] });
  const data = new GameData(db, fixture<DbTexts>({ champions: {}, items: texts, runes: {}, summoners: {} }), (rel) => rel);

  assert.deepStrictEqual(data.item(1)?.effects, [{ name: 'A', text: 'Lasts 25 seconds.' }]);
  assert.strictEqual(data.item(2)?.effects, undefined);
});

test('an effect without a name is told by its item', () => {
  const texts = { 1: { name: 'Um', plaintext: '', description: '', effects: [{ name: 'Lâmina', text: '' }, { name: '', text: '' }] } };
  const db = fixture<Db>({ meta: null, champions: [], items: [item(1, 'legendary')], runes: { trees: [], shards: [] }, summoners: [] });
  const data = new GameData(db, fixture<DbTexts>({ champions: {}, items: texts, runes: {}, summoners: {} }), (rel) => rel);

  assert.deepStrictEqual([data.effectName(1, 0), data.effectName(1, 1), data.effectName(1, 7), data.effectName(9, 0)], ['Lâmina', 'Um', 'Um', '?']);
});

test('a base without measurements of the engine has none, instead of failing', () => {
  const db = fixture<Db>({ meta: null, champions: [], items: [], runes: { trees: [], shards: [] }, summoners: [] });
  const texts = fixture<DbTexts>({ champions: {}, items: {}, runes: {}, summoners: {} });
  for (const base of [undefined, {}, { progress: null }]) assert.deepStrictEqual(new GameData(db, texts, (rel) => rel, 1, base).progress, []);
});

test('the force of the champions and the measurements of the engine are kept together, alone or not at all', () => {
  const db = fixture<Db>({ meta: null, champions: [], items: [], runes: { trees: [], shards: [] }, summoners: [] });
  const texts = fixture<DbTexts>({ champions: {}, items: {}, runes: {}, summoners: {} });
  const force: Force = { patch: '16.1', fights: 9, minutes: [], lanes: {} };
  const reading = fixture<ProgressReading>({ patch: '16.1' });
  const progress = { readings: [reading] };
  const kept = [{ force, progress }, { force }, { progress }, {}].map((base) => {
    const data = new GameData(db, texts, (rel) => rel, 1, base);
    return [data.force, data.progress];
  });

  assert.deepStrictEqual(kept, [[force, [reading]], [force, []], [null, [reading]], [null, []]]);
});
