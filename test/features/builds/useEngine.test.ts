// What a screen shows of the engine's answers as questions change under it.
import { afterEach, test, vi } from 'vitest';
import assert from 'node:assert';
import { act } from 'react';
import { Answers } from '../../../src/features/builds/Answers.ts';
import { EngineService } from '../../../src/features/builds/EngineService.ts';
import { useEngine } from '../../../src/features/builds/hooks/useEngine.ts';
import { StaleBase } from '../../../src/features/builds/StaleBase.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { fixture } from '../../helpers.ts';
import { deferred, renderHook } from '../../renderHook.ts';

const BLANK = { value: undefined, error: null, old: false };

afterEach(() => { vi.restoreAllMocks(); });

// Each key is answered when the test says; `asked` lists them as they were asked, each with what was
// on screen.
async function screen(start: string) {
  const registry = new ServiceRegistry();
  registry.add(EngineService, fixture<EngineService>({ answers: new Answers() }));
  const asked: [string, string | undefined][] = [];
  const pending: Record<string, ReturnType<typeof deferred<string>>> = {};
  const question = (key: string) => ({
    key, ask: (last: string | undefined) => { asked.push([key, last]); pending[key] = deferred<string>(); return pending[key].promise; },
  });
  let key: string | null = start;
  const hook = await renderHook(() => useEngine(key === null ? null : question(key)), registry);
  return {
    asked, hook,
    show: async (next: string | null) => { key = next; await hook.rerender(); },
    answer: (of: string, value: string) => act(async () => { pending[of].resolve(value); }),
    fail: (of: string, error: unknown) => act(async () => { pending[of].reject(error); }),
  };
}

test('the answer on screen stays until the next one, and one already given is there on the first render', async () => {
  const { hook, asked, show, answer } = await screen('a');
  assert.deepStrictEqual(hook.current, BLANK);
  await answer('a', 'A');
  await show('b');
  assert.deepStrictEqual(hook.current, { value: 'A', error: null, old: true });
  await answer('b', 'B');
  const before = hook.renders.length;
  await show('a');

  assert.deepStrictEqual(hook.renders[before], { value: 'A', error: null, old: false });
  assert.deepStrictEqual(asked, [['a', undefined], ['b', 'A']]);
});

test('a late answer to an older question is dropped', async () => {
  const { hook, show, answer } = await screen('a');
  await show('b');
  await answer('a', 'A');
  assert.deepStrictEqual(hook.current, BLANK);
  await answer('b', 'B');

  assert.deepStrictEqual(hook.current, { value: 'B', error: null, old: false });
});

test('an error is told beside the old answer, and the next question recovers', async () => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
  const { hook, show, answer, fail } = await screen('a');
  await answer('a', 'A');
  await show('b');
  await fail('b', new Error('no database'));
  assert.deepStrictEqual([hook.current.value, hook.current.old], ['A', true]);
  assert.match(String(hook.current.error), /no database/);

  await show('c');
  assert.strictEqual(hook.current.error, null);
  await answer('c', 'C');
  assert.deepStrictEqual(hook.current, { value: 'C', error: null, old: false });
});

test('an answer of another database is dropped without an error', async () => {
  const { hook, show, answer, fail } = await screen('a');
  await answer('a', 'A');
  await show('b');
  await fail('b', new StaleBase());

  assert.deepStrictEqual(hook.current, { value: 'A', error: null, old: true });
});

test('asking nothing forgets the answer', async () => {
  const { hook, show, answer } = await screen('a');
  await answer('a', 'A');
  await show(null);
  assert.deepStrictEqual(hook.current, BLANK);
  await show('b');

  assert.deepStrictEqual(hook.current, BLANK);
});
