// A window is prepared until the engine's first answer, not until the client's rune pages are
// read.
import { afterEach, beforeEach, test, vi } from 'vitest';
import assert from 'node:assert';
import { Answers } from '../../../src/features/builds/Answers.ts';
import type { EngineService } from '../../../src/features/builds/EngineService.ts';
import { prepare, type Question } from '../../../src/features/builds/question.ts';
import { fixture } from '../../helpers.ts';
import { deferred } from '../../renderHook.ts';

beforeEach(() => { vi.useFakeTimers(); });
afterEach(() => { vi.useRealTimers(); });

function setup() {
  const engine = fixture<EngineService>({ views: new Answers() });
  const answer = deferred<string>();
  let publish!: (partial: string) => void;
  let asked = 0;
  const question: Question<string> = { key: 'q', ask: (show) => { asked++; publish = show; return answer.promise; } };
  let ready = false;
  const open = () => { void prepare(engine, question).then(() => { ready = true; }); };
  const after = async (ms: number) => { await vi.advanceTimersByTimeAsync(ms); return ready; };
  return { engine, answer, publish: (partial: string) => publish(partial), asked: () => asked, open, after };
}

test('it is ready with the first, partial answer, long before the rest', async () => {
  const { engine, publish, open, after } = setup();
  open();
  assert.strictEqual(await after(0), false);
  publish('part');

  assert.strictEqual(await after(0), true);
  assert.deepStrictEqual([engine.views.handedTo('q'), engine.views.peek('q')], ['part', undefined]);
});

test('an engine that does not answer does not hold the window back for long', async () => {
  const { open, after } = setup();
  open();

  assert.strictEqual(await after(299), false);
  assert.strictEqual(await after(1), true);
});

test('a whole answer is handed to the window and kept, and not asked for again', async () => {
  const { engine, answer, asked, open, after } = setup();
  open();
  answer.resolve('all');
  await after(0);
  open();

  assert.deepStrictEqual([engine.views.handedTo('q'), engine.views.peek('q'), asked()], ['all', 'all', 1]);
});

test('an answer after a failed read opens the window with it and is not kept', async () => {
  const { engine, answer, open, after } = setup();
  open();
  answer.resolve({ pagesUnread: true } as unknown as string);

  assert.strictEqual(await after(0), true);
  assert.deepStrictEqual([engine.views.handedTo('q'), engine.views.peek('q')], [{ pagesUnread: true }, undefined]);
});

test('a failure does not hold the window back', async () => {
  const { engine, answer, open, after } = setup();
  open();
  answer.reject(new Error('no database'));

  assert.strictEqual(await after(0), true);
  assert.strictEqual(engine.views.handedTo('q'), undefined);
});
