// The language files must stay interchangeable: a missing key falls back to English unnoticed,
// and a mistyped {param} would be shown to the player as is.
import { test } from 'vitest';
import assert from 'node:assert';
import fs from 'node:fs';
import path from 'node:path';
import en from '../../src/lang/en.json';
import ptBR from '../../src/lang/pt-BR.json';

const LANGS: Record<string, Record<string, string>> = { en, 'pt-BR': ptBR };
const paramsOf = (text: string) => [...new Set(text.match(/\{\w+\}/g))].sort();

test('both languages have the same keys', () => {
  assert.deepStrictEqual(Object.keys(ptBR).sort(), Object.keys(en).sort());
});

test('every text the screens name is there', () => {
  const src = path.join(import.meta.dirname, '..', '..', 'src');
  const code = fs.readdirSync(src, { recursive: true, encoding: 'utf8' }).filter((file) => /\.tsx?$/.test(file))
    .map((file) => fs.readFileSync(path.join(src, file), 'utf8')).join('\n');
  const named = [...code.matchAll(/\bt\('([\w.]+)'/g)].map(([, key]) => key);

  assert.ok(named.length > 100);
  assert.deepStrictEqual([...new Set(named)].filter((key) => !(key in en)), []);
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
