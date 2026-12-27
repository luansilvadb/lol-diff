import { test } from 'vitest';
import assert from 'node:assert';
import { abilityMeta, abilityRanks, isEvenProgression, joinList, kitLine, recordLine } from '../../../src/features/database/championText.ts';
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

test('a role with the name of the class is said once', () => {
  const thresh = { positions: ['SUPPORT'], tags: ['Support', 'Tank'], damageType: 'AP', attackType: 'RANGED' };
  const jinx = { positions: ['BOTTOM'], tags: ['Marksman'], damageType: 'AD', attackType: 'RANGED' };

  assert.deepStrictEqual([kitLine(thresh, t), kitLine(jinx, t)], ['Suporte e tanque, dano mágico à distância.', 'Atirador, dano físico à distância.']);
  assert.strictEqual(kitLine({ ...jinx, positions: ['BOTTOM', 'MIDDLE'] }, t), 'Atirador e Meio. Atirador, dano físico à distância.');
});

test('ability numbers show what there is, leaving out a range across the map', () => {
  assert.strictEqual(abilityMeta({ cooldown: '9/8/7/6/5', cost: '30', range: '700' }, t, 'pt-BR'), 'recarga de 9 a 5 s, custo 30, alcance 700');
  assert.strictEqual(abilityMeta({ cooldown: '0.8', cost: '0', range: '25000' }, t, 'pt-BR'), 'recarga de 0,8 s');
});

test('the small number of an ability that only touches its caster is no range', () => {
  assert.deepStrictEqual([{ cost: '25', range: '1' }, { cost: '25', range: '20/20' }, { range: '125' }].map((a) => abilityMeta(a, t, 'pt-BR')),
    ['custo 25', 'custo 25', 'alcance 125']);
});

test('a record says games and win rate', () => {
  assert.deepStrictEqual([recordLine(8, 6, t), recordLine(1, 0, t), recordLine(0, 0, t)],
    ['8 partidas, 75% de vitórias', '1 partida, 0% de vitórias', 'nenhuma partida']);
});

test('only a same step from rank to rank is told by the first and last value', () => {
  assert.deepStrictEqual([['9', '8', '7'], ['0.9', '0.8', '0.7'], ['60', '60'], ['100', '100', '0'], ['3000', '4500', '6000', '3000', '3000']].map(isEvenProgression),
    [true, true, true, false, false]);
});

test('an uneven list is shown whole', () => {
  assert.strictEqual(abilityMeta({ cost: '100/100/0', range: '3000/4500/6000/3000/3000' }, t, 'pt-BR'), 'custo 100/100/0, alcance 3.000/4.500/6.000/3.000/3.000');
  assert.strictEqual(abilityMeta({ range: '25000/25000' }, t, 'pt-BR'), '');
});

test('the tooltip lists every rank of each figure there is', () => {
  assert.deepStrictEqual(abilityRanks({ cooldown: '9/8/7', cost: '0', range: '25000' }, t, 'pt-BR'), ['Recarga: 9 / 8 / 7 s']);
  assert.deepStrictEqual(abilityRanks({ cost: '30', range: '3000/4500' }, new Translator('en').t, 'en'), ['Cost: 30', 'Range: 3,000 / 4,500']);
});
