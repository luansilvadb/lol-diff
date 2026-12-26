// Names of the database inside a sentence: what the engine sends is an id.
import { test } from 'vitest';
import assert from 'node:assert';
import { Translator } from '../../../src/shared/i18n/Translator.ts';

const translator = new Translator('pt-BR', (id) => `campeão ${id}`, (item, place) => `efeito ${place} de ${item}`);

test('an effect is told by its name in the language, whatever item it is of', () => {
  assert.strictEqual(translator.t('build.why.effectNamed', { effect: 3078, place: 1 }), 'efeito 1 de 3078 é o que mais pesa aqui');
});

test('champions of a sentence have their names too', () => {
  assert.strictEqual(translator.t('why.because.againstTwo', { champ: 'Zed', enemy: 'Vi' }), 'rende mais contra campeão Zed e campeão Vi');
});
