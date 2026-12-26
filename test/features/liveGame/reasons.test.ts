// Why an item is worth buying, in words.
import { test } from 'vitest';
import assert from 'node:assert';
import { reasonTexts, shortReason } from '../../../src/features/liveGame/reasons.ts';

const texts: Record<string, string> = { 'build.armor': 'Armadura — dano físico', 'build.why.team': 'Forte nas lutas em time', 'stat.ap': 'Poder', 'stat.mr': 'Resistência', 'live.short.armor': 'Armadura contra dano físico' };
const t = (key: string) => texts[key] ?? key;

test('reasons are translated, without the dash of the longer ones', () => {
  assert.deepStrictEqual(reasonTexts(t, { reasons: [{ key: 'build.armor' }, { key: 'build.why.team' }], stats: ['ap'] }), ['Armadura: dano físico', 'Forte nas lutas em time']);
});

test('without a reason, what the item gives says why', () => {
  assert.deepStrictEqual(reasonTexts(t, { reasons: [], stats: ['ap', 'mr'] }), ['Poder, Resistência']);
  assert.deepStrictEqual(reasonTexts(t, { reasons: [], stats: [] }), []);
});

test('an option says its first reason in one short line', () => {
  assert.strictEqual(shortReason(t, { reasons: [{ key: 'build.armor' }], stats: [] }), 'Armadura contra dano físico');
  assert.strictEqual(shortReason(t, { reasons: [{ key: 'build.why.team' }], stats: [] }), 'Forte nas lutas em time');
  assert.strictEqual(shortReason(t, { reasons: [], stats: [] }), '');
});
