// The words of the scoreboard.
import { test } from 'vitest';
import assert from 'node:assert';
import { damageProfile, fittedSize, objectiveCounts, titleSize } from '../../../src/features/liveGame/headline.ts';
import type { Objectives } from '../../../src/core/live/types.ts';

const split = (ad: number, ap: number) => ({ key: 'threat.damageSplit', params: { ad, ap } });

test('the damage is named by what the team mostly does', () => {
  assert.strictEqual(damageProfile([split(94, 6)])?.kind, 'physical');
  assert.strictEqual(damageProfile([split(30, 70)])?.kind, 'magic');
  assert.strictEqual(damageProfile([split(55, 45)])?.kind, 'mixed');
});

test('the other threats follow in a fixed order, and without a split there is nothing to say', () => {
  const profile = damageProfile([split(50, 50), { key: 'threat.tanks' }, { key: 'threat.burst' }, { key: 'threat.unknown' }]);
  assert.deepStrictEqual(profile?.also, ['assassins', 'tanks']);
  assert.strictEqual(damageProfile([{ key: 'threat.tanks' }]), null);
});

test('only the objectives a team took are counted', () => {
  const o: Objectives = { kills: 3, dragons: ['Fire', 'Air'], barons: 0, heralds: 1, grubs: 0, atakhan: 0, towers: 2, inhibs: 0 };
  assert.deepStrictEqual(objectiveCounts(o), [{ key: 'dragons', n: 2 }, { key: 'heralds', n: 1 }, { key: 'towers', n: 2 }]);
});

test('longer names are set smaller', () => {
  assert.strictEqual(titleSize('Ahri'), '');
  assert.strictEqual(titleSize('Malzahar'), 'long');
  assert.strictEqual(titleSize('Aurelion Sol'), 'xlong');
});

test('a long name grows as far as the room allows, never under its fallback size nor over the full one', () => {
  assert.strictEqual(fittedSize(28, 44, 200, 250), 35);
  assert.strictEqual(fittedSize(28, 44, 200, 900), 44);
  assert.strictEqual(fittedSize(28, 44, 200, 150), 28);
  assert.strictEqual(fittedSize(28, 44, 0, 150), 28);
});
