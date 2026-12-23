import { test } from 'vitest';
import assert from 'node:assert';
import { MAX_LEVEL, statRows } from '../../../src/features/database/championStats.ts';
import { loadDatabase } from '../../helpers.ts';

const ahri = loadDatabase().byId.Ahri.stats;
const at = (level: number, locale = 'en-GB') => Object.fromEntries(statRows(ahri, level, locale));
const grouped = (v: number, digits: number) => v.toLocaleString('en-GB', { minimumFractionDigits: digits, maximumFractionDigits: digits });

test('level 1 shows the base stats', () => {
  assert.strictEqual(at(1)['stat.hp'], ahri.hp.toFixed(0));
  assert.strictEqual(at(1)['stat.as'], ahri.attackspeed.toFixed(3));
  assert.strictEqual(at(1)['stat.ms'], String(ahri.movespeed));
});

test('at the last level each growth has been added seventeen times', () => {
  assert.strictEqual(at(MAX_LEVEL)['stat.hp'], grouped(ahri.hp + ahri.hpperlevel * 17, 0));
  assert.strictEqual(at(MAX_LEVEL)['stat.armor'], (ahri.armor + ahri.armorperlevel * 17).toFixed(1));
});

test('the figures are written for the language', () => {
  assert.strictEqual(at(1, 'pt-BR')['stat.as'], ahri.attackspeed.toFixed(3).replace('.', ','));
  assert.strictEqual(at(MAX_LEVEL, 'pt-BR')['stat.hp'], (ahri.hp + ahri.hpperlevel * 17).toLocaleString('pt-BR', { maximumFractionDigits: 0 }));
});
