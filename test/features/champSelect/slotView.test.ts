import { test } from 'vitest';
import assert from 'node:assert';
import { describeSlot, type SlotFacts } from '../../../src/features/champSelect/slotView.ts';

const facts = (over: Partial<SlotFacts> = {}): SlotFacts =>
  ({ side: 'ally', live: true, member: { cellId: 1, championId: null, role: null }, champion: null, mine: false, opponent: false, target: false, ...over });

test('a slot being filled says so', () => {
  assert.deepStrictEqual(describeSlot(facts({ target: true })), { nameKey: 'draft.picking', lineKey: null, tone: 'text', ring: 'target' });
});

test('the player slot is named after them, with what is left to do', () => {
  assert.deepStrictEqual(describeSlot(facts({ mine: true, champion: 'Ahri' })), { nameKey: 'draft.you', lineKey: 'draft.slotPicking', tone: 'text', ring: 'mine' });
  assert.equal(describeSlot(facts({ mine: true, champion: 'Ahri', member: { cellId: 1, championId: 'Ahri', role: null, locked: true } })).lineKey, 'draft.slotMine');
  assert.deepStrictEqual(describeSlot(facts({ mine: true, live: false })), { nameKey: 'draft.you', lineKey: 'draft.slotChoose', tone: 'text', ring: 'mine-empty' });
});

test('the lane opponent is lit in the enemy colour', () => {
  assert.deepStrictEqual(describeSlot(facts({ side: 'enemy', champion: 'Zed', opponent: true })), { nameKey: null, lineKey: 'draft.slotOpponent', tone: 'enemy', ring: 'opponent' });
});

test('empty slots wait for a pick live and ask for one by hand', () => {
  assert.equal(describeSlot(facts()).nameKey, 'draft.picking');
  assert.deepStrictEqual(describeSlot(facts({ member: null })), { nameKey: 'draft.empty', lineKey: null, tone: 'soft', ring: 'none' });
  assert.equal(describeSlot(facts({ member: null, live: false })).nameKey, 'draft.choose');
});

test('live, a deduced lane and an ally intent are told', () => {
  const member = { cellId: 1, championId: 'Lux', role: null };

  assert.equal(describeSlot(facts({ champion: 'Lux', member: { ...member, inferred: true } })).lineKey, 'draft.slotInferred');
  assert.equal(describeSlot(facts({ champion: 'Lux', member: { ...member, hovering: true } })).lineKey, 'draft.slotIntent');
  assert.equal(describeSlot(facts({ champion: 'Lux', member })).lineKey, null);
});

test('an enemy still pointing says so before how their lane was found', () => {
  const member = { cellId: 5, championId: 'Zed', role: null, inferred: true };

  assert.equal(describeSlot(facts({ side: 'enemy', champion: 'Zed', member: { ...member, hovering: true } })).lineKey, 'draft.slotIntent');
  assert.equal(describeSlot(facts({ side: 'enemy', champion: 'Zed', member })).lineKey, 'draft.slotInferred');
});
