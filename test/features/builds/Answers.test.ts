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

test('the latest 64 answers are kept, and keeping one again makes it the latest', () => {
  const answers = new Answers();
  for (let i = 0; i < 64; i++) answers.keep(`q${i}`, i);
  answers.keep('q0', 0);
  answers.keep('q64', 64);

  assert.deepStrictEqual(['q0', 'q1', 'q2', 'q64'].map((key) => answers.peek(key)), [0, undefined, 2, 64]);
});

test('an answer worked out after a failed read of the client is not kept', () => {
  const answers = new Answers();
  answers.keep('q', { pagesUnread: true });

  assert.strictEqual(answers.peek('q'), undefined);
});

test('what was worked out ahead of a screen goes to its question only', () => {
  const answers = new Answers();
  answers.hand('q', 'part');

  assert.deepStrictEqual([answers.handedTo('q'), answers.handedTo('other'), answers.peek('q')], ['part', undefined, undefined]);
});

test('a question prepared late does not take the place of a newer one, and only the latest 8 are held', () => {
  const answers = new Answers();
  answers.hand('newer', 'B');
  answers.hand('older', 'A');
  assert.deepStrictEqual([answers.handedTo('newer'), answers.handedTo('older')], ['B', 'A']);
  for (let i = 0; i < 7; i++) answers.hand(`q${i}`, i);

  assert.deepStrictEqual(['newer', 'older', 'q6'].map((key) => answers.handedTo(key)), [undefined, 'A', 6]);
});
