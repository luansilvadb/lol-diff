import { test } from 'vitest';
import assert from 'node:assert';
import { matches, plain } from '../../../src/features/database/search.ts';

test('search ignores accents and case', () => {
  assert.strictEqual(plain('Ápice Ímpeto'), 'apice impeto');
  assert.deepStrictEqual([matches('apice', 'Ápice da Tempestade'), matches('  ÁPICE ', 'apice'), matches('zed', 'Ahri')], [true, true, false]);
});

test('any of the texts counts, and nothing typed matches all', () => {
  assert.deepStrictEqual([matches('nunu', 'Nunu e Willump', 'Nunu'), matches('boots', 'Botas', 'Boots'), matches('', 'x')], [true, true, true]);
});
