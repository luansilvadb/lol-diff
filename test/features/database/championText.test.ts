import { test } from 'vitest';
import assert from 'node:assert';
import { abilityMeta, joinList, kitLine, rankRange, recordLine } from '../../../src/features/database/championText.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';

const { t } = new Translator('pt-BR');

test('lists read as a sentence', () => {
  assert.deepStrictEqual([joinList([], ' e '), joinList(['a'], ' e '), joinList(['a', 'b', 'c'], ' e ')], ['', 'a', 'a, b e c']);
});

test('the kit line says the roles, classes, damage and reach', () => {
  const ahri = { positions: ['MIDDLE'], tags: ['Mage', 'Assassin'], damageType: 'AP', attackType: 'RANGED' };

  assert.strictEqual(kitLine(ahri, t), 'Meio. Mago e assassino, dano mágico à distância.');
  assert.strictEqual(kitLine(ahri, new Translator('en').t), 'Mid. Mage and assassin, ranged magic damage.');
});

test('a rank list gives its first and last value, nothing when always zero', () => {
  assert.deepStrictEqual([rankRange('9/8/7/6/5'), rankRange('7'), rankRange('0'), rankRange('0/0'), rankRange(undefined)],
    [{ from: '9', to: '5' }, { from: '7', to: '7' }, null, null, null]);
});

test('ability numbers show what there is, leaving out a range across the map', () => {
  assert.strictEqual(abilityMeta({ cooldown: '9/8/7/6/5', cost: '30', range: '700' }, t, 'pt-BR'), 'recarga de 9 a 5 s, custo 30, alcance 700');
  assert.strictEqual(abilityMeta({ cooldown: '0.8', cost: '0', range: '25000' }, t, 'pt-BR'), 'recarga de 0,8 s');
});

test('a record says games and win rate', () => {
  assert.deepStrictEqual([recordLine(8, 6, t), recordLine(1, 0, t), recordLine(0, 0, t)],
    ['8 partidas, 75% de vitórias', '1 partida, 0% de vitórias', 'nenhuma partida']);
});
