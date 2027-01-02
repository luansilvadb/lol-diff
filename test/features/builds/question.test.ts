// Asking ahead of the screen that shows the answer.
import { test } from 'vitest';
import assert from 'node:assert';
import { Answers } from '../../../src/features/builds/Answers.ts';
import type { EngineService } from '../../../src/features/builds/EngineService.ts';
import { prepare } from '../../../src/features/builds/question.ts';
import { fixture } from '../../helpers.ts';

test('once prepared the answer is there for the screen, and a failure is left for the screen to find', async () => {
  const engine = fixture<EngineService>({ answers: new Answers() });
  await prepare(engine, { key: 'good', ask: async () => 'yes' });
  await prepare(engine, { key: 'bad', ask: () => Promise.reject(new Error('no database')) });

  assert.deepStrictEqual([engine.answers.peek('good'), engine.answers.peek('bad')], ['yes', undefined]);
});
