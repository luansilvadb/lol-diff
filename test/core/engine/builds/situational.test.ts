// What the enemy threats make an item worth: which rules fire and in what order.
import { test } from 'vitest';
import assert from 'node:assert';
import { fixture } from '../../../helpers.ts';
import { situational } from '../../../../src/core/engine/builds/situational.ts';
import type { Item } from '../../../../src/core/data/types.ts';
import type { Threats } from '../../../../src/core/engine/types.ts';

const calm: Threats = { ad: 0, ap: 0, healing: 0, tanks: 0, burstAD: 0, burstAP: 0, cc: 0, autoAttack: 0, shields: 0, empty: false };
const item = (stats: Record<string, number>, flags: string[]) =>
  fixture<Item>({ features: { stats, flags: Object.fromEntries(flags.map((f) => [f, true])), passives: [] } });
const all = item({ armorPen: 30, armor: 40 }, ['grievous', 'maxHpDamage', 'stasis', 'spellshield']);
const angry: Threats = { ...calm, ad: 0.8, ap: 0.6, healing: 0.6, burstAD: 0.3, defence: { armor: 150, mr: 50, hp: 3000 } };

test('reasons come in the order of the rules, with the enemy number that explains them', () => {
  const reasons = situational(all, 'marksman', angry);
  assert.deepStrictEqual(reasons.map((r) => r.key), ['build.grievous', 'build.penVsArmor', 'build.vsHealth', 'build.armor', 'build.stasis', 'build.spellshield']);
  assert.deepStrictEqual(reasons[1].params, { armor: 150 });
  assert.ok(!('params' in reasons[0]));
});

test('a reason worth nothing is left out', () => {
  // Armour just over the floor is not a reason to buy penetration yet.
  const keys = situational(all, 'marksman', { ...calm, defence: { armor: 91, mr: 30, hp: 2000 } }).map((r) => r.key);
  assert.deepStrictEqual(keys, []);
});

test('a style that deals no damage gets no penetration reason', () => {
  for (const t of [angry, { ...calm, tanks: 1 }]) {
    assert.ok(situational(all, 'enchanter', t).every((r) => !['build.penVsArmor', 'build.vsHealth', 'build.penVsTanks'].includes(r.key)));
  }
});
