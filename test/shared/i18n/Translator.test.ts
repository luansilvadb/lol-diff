// Names of the database inside a sentence: what the engine sends is an id.
import { test } from 'vitest';
import assert from 'node:assert';
import { Translator } from '../../../src/shared/i18n/Translator.ts';

const name = (id: string) => `<${id}>`;

test('a champion of a sentence has its name', () => {
  assert.strictEqual(new Translator('pt-BR', name).t('draft.short.goodAgainst', { champs: 'Zed' }), 'bom contra <Zed>');
});

test('several champions are a list in the language', () => {
  const said = (lang: string, champs: string) => new Translator(lang, name).t('why.healers', { champs });

  assert.strictEqual(said('pt-BR', 'Zed'), 'Corta a cura de <Zed>');
  assert.strictEqual(said('pt-BR', 'Zed,Darius'), 'Corta a cura de <Zed> e <Darius>');
  assert.strictEqual(said('en', 'Zed,Darius,Vi'), 'Cuts the healing of <Zed>, <Darius> and <Vi>');
});
