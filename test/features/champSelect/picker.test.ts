import { test } from 'vitest';
import assert from 'node:assert';
import type { Role } from '../../../src/core/data/types.ts';
import { firstFree, fold, isMySlot, pickerList, takenChampions, targetId, valueAt } from '../../../src/features/champSelect/picker.ts';
import type { DraftModel } from '../../../src/features/champSelect/types.ts';
import { fixture } from '../../helpers.ts';

const champion = (id: string, name: string, ...positions: Role[]) => ({ id, name, positions });
const all = () => [champion('Ahri', 'Ahri', 'MIDDLE'), champion('Kaisa', "Kai'Sa", 'BOTTOM'), champion('Zed', 'Zed', 'MIDDLE')];
const ids = (list: { id: string }[]) => list.map((c) => c.id);
const model = fixture<DraftModel>({
  myRole: 'MIDDLE', bans: ['Yasuo'], allyBans: ['Yasuo', null], enemyBans: [null, null],
  allies: [{ championId: null }, { championId: null }, { championId: 'Ahri' }], enemies: [{ championId: 'Zed' }],
});

test('folding ignores case and accents', () => {
  assert.equal(fold('  Órgão '), 'orgao');
});

test('without a search the lane filters, best score first and whoever has none last', () => {
  assert.deepStrictEqual(ids(pickerList(all(), { text: '', role: 'MIDDLE', scores: { Zed: 1.4, Ahri: -2 } })), ['Zed', 'Ahri']);
  assert.deepStrictEqual(ids(pickerList(all(), { text: '', role: null, scores: { Zed: -2.5 } })), ['Zed', 'Ahri', 'Kaisa']);
  assert.deepStrictEqual(ids(pickerList(all(), { text: '', role: null, scores: null })), ['Ahri', 'Kaisa', 'Zed']);
});

test('the lane of the slot also lists whoever was measured there, and no other lane does', () => {
  const scores = { Zed: 1.4, Kaisa: 2 };

  assert.deepStrictEqual(ids(pickerList(all(), { text: '', role: 'MIDDLE', lane: 'MIDDLE', scores })), ['Kaisa', 'Zed', 'Ahri']);
  assert.deepStrictEqual(ids(pickerList(all(), { text: '', role: 'SUPPORT', lane: 'MIDDLE', scores })), []);
  assert.deepStrictEqual(ids(pickerList(all(), { text: '', role: 'MIDDLE', lane: 'MIDDLE', scores: null })), ['Ahri', 'Zed']);
});

test('a search looks in every lane, names starting with it first', () => {
  assert.deepStrictEqual(ids(pickerList(all(), { text: 'A', role: 'MIDDLE', scores: null })), ['Ahri', 'Kaisa']);
  assert.deepStrictEqual(ids(pickerList(all(), { text: 'sa', role: 'MIDDLE', scores: null })), ['Kaisa']);
});

test('champions elsewhere are taken, the one in the slot is not', () => {
  const taken = takenChampions(model, 'Zed');

  assert.deepStrictEqual([...taken].sort(), ['Ahri', 'Yasuo']);
  assert.equal(firstFree(all(), taken)?.id, 'Kaisa');
});

test('a slot knows its champion and whether it is the player own', () => {
  const mine = { kind: 'pick', side: 'ally', index: 2 } as const;

  assert.deepStrictEqual([valueAt(model, mine), valueAt(model, { kind: 'ban', side: 'ally', index: 0 })], ['Ahri', 'Yasuo']);
  assert.deepStrictEqual([isMySlot(model, mine), isMySlot(model, { ...mine, side: 'enemy' }), isMySlot(model, { ...mine, kind: 'ban' })], [true, false, false]);
  assert.equal(targetId(mine), 'draft-pick-ally-2');
});
