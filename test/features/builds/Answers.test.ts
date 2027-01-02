// What was already answered is not asked again, and only so much of it is kept.
import { test } from 'vitest';
import assert from 'node:assert';
import { Answers } from '../../../src/features/builds/Answers.ts';
import { deferred } from '../../renderHook.ts';

test('a question is asked once, also while its answer is on the way', async () => {
  const answers = new Answers();
  const answer = deferred<string>();
  let asked = 0;
  const run = () => { asked++; return answer.promise; };
  const both = Promise.all([answers.ask('q', run), answers.ask('q', run)]);
  answer.resolve('yes');

  assert.deepStrictEqual(await both, ['yes', 'yes']);
  assert.strictEqual(await answers.ask('q', run), 'yes');
  assert.deepStrictEqual([asked, answers.peek('q')], [1, 'yes']);
});

test('a failed question is not kept and is asked again', async () => {
  const answers = new Answers();

  await assert.rejects(answers.ask('q', () => Promise.reject(new Error('no database'))), /no database/);
  assert.strictEqual(answers.peek('q'), undefined);
  assert.strictEqual(await answers.ask('q', async () => 'yes'), 'yes');
});

test('the newest 64 answers are kept', async () => {
  const answers = new Answers();
  for (let i = 0; i < 65; i++) await answers.ask(`q${i}`, async () => i);

  assert.deepStrictEqual(['q0', 'q1', 'q64'].map((key) => answers.peek(key)), [undefined, 1, 64]);
});
