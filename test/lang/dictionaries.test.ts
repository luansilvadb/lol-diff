// The language files must stay interchangeable: a missing key falls back to English unnoticed,
// and a mistyped {param} would be shown to the player as is.
import { test } from 'vitest';
import assert from 'node:assert';
import en from '../../src/lang/en.json';
import ptBR from '../../src/lang/pt-BR.json';

const LANGS: Record<string, Record<string, string>> = { en, 'pt-BR': ptBR };
const paramsOf = (text: string) => [...new Set(text.match(/\{\w+\}/g))].sort();

test('both languages have the same keys', () => {
  assert.deepStrictEqual(Object.keys(ptBR).sort(), Object.keys(en).sort());
});

test('no text is empty', () => {
  const empty = Object.entries(LANGS).flatMap(([lang, dict]) => Object.keys(dict).filter((k) => !dict[k].trim()).map((k) => `${lang}: ${k}`));

  assert.deepStrictEqual(empty, []);
});

test('every text has the same parameters in both languages', () => {
  const params = (dict: Record<string, string>) => Object.fromEntries(Object.keys(en).map((k) => [k, paramsOf(dict[k] ?? '')]));

  assert.deepStrictEqual(params(ptBR), params(en));
});

test('no text joins clauses with a dash', () => {
  const dashed = Object.entries(LANGS).flatMap(([lang, dict]) => Object.keys(dict).filter((k) => / [—–] /.test(dict[k])).map((k) => `${lang}: ${k}`));

  assert.deepStrictEqual(dashed, []);
});
