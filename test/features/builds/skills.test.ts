import { test } from 'vitest';
import assert from 'node:assert';
import { priorityText, skillTone } from '../../../src/features/builds/skills.ts';

test('the ultimate stands out and the basics follow their priority', () => {
  assert.deepStrictEqual(['R', 'Q', 'W', 'E'].map((k) => skillTone(k, ['Q', 'W', 'E'])), ['ult', 'first', 'second', 'last']);
  assert.strictEqual(priorityText(['Q', 'W', 'E'], ', depois '), 'Q, depois W, depois E');
});
