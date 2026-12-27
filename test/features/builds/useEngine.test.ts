// What a screen shows of the engine's answers as questions change under it.
import { afterEach, test, vi } from 'vitest';
import assert from 'node:assert';
import { act } from 'react';
import { Answers } from '../../../src/features/builds/Answers.ts';
import { EngineService } from '../../../src/features/builds/EngineService.ts';
import { useEngine } from '../../../src/features/builds/hooks/useEngine.ts';
import type { Question } from '../../../src/features/builds/question.ts';
import { StaleBase } from '../../../src/features/builds/StaleBase.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { fixture } from '../../helpers.ts';
import { deferred, renderHook } from '../../renderHook.ts';

afterEach(() => { vi.restoreAllMocks(); });

// Each key is answered when the test says; `asked` lists them as they were asked.
async function screen(start: string | null = 'a', views = new Answers()) {
  const registry = new ServiceRegistry();
  const engine = registry.add(EngineService, fixture<EngineService>({ views }));
  const asked: string[] = [];
  const pending: Record<string, ReturnType<typeof deferred<string>> & { publish?: (part: string) => unknown }> = {};
  const question = (key: string): Question<string> => ({
    key,
    ask: (publish) => { asked.push(key); pending[key] = { ...deferred<string>(), publish }; return pending[key].promise; },
    alsoFor: (answer) => [`also ${answer}`],
  });
  let key = start;
  const mount = () => renderHook(() => useEngine(key === null ? null : question(key)), registry);
  const hook = await mount();
  return {
    engine, asked, hook, mount, pending,
    show: async (next: string | null) => { key = next; await hook.rerender(); },
    answer: (of: string, value: string) => act(async () => { pending[of].resolve(value); }),
    fail: (of: string, error: unknown) => act(async () => { pending[of].reject(error); }),
    publish: (of: string, part: string) => act(async () => { pending[of].publish!(part); }),
  };
}

test('an answer that arrives late does not replace the one of a newer question', async () => {
  const { hook, show, answer, publish } = await screen('a');
  await show('b');
  // Nothing of the newer one is kept yet, so only the order protects what is on screen.
  await publish('b', 'part of B');
  await publish('a', 'part of A');
  await answer('a', 'A');
  assert.strictEqual(hook.current.value, 'part of B');
  await answer('b', 'B');

  assert.strictEqual(hook.current.value, 'B');
});

test('a screen that was left, or asks something else, says it wants no more of the answer', async () => {
  const { hook, pending, show } = await screen('a');
  const part = async (of: string) => {
    let wanted: unknown;
    await act(async () => { wanted = pending[of].publish!('part'); });
    return wanted;
  };
  assert.strictEqual(await part('a'), true);
  await show('b');
  assert.deepStrictEqual([await part('a'), await part('b')], [false, true]);
  await hook.unmount();

  assert.strictEqual(await part('b'), false);
});

test('the answer on screen stays until the next one, and one already given is there at once', async () => {
  const { hook, engine, asked, show, answer } = await screen('a');
  assert.deepStrictEqual(hook.current, { value: undefined, error: null, old: false });
  await answer('a', 'A');
  await show('b');
  assert.deepStrictEqual(hook.current, { value: 'A', error: null, old: true });
  await answer('b', 'B');
  const before = hook.renders.length;
  await show('a');

  assert.deepStrictEqual([hook.renders[before].value, asked], ['A', ['a', 'b']]);
  assert.strictEqual(engine.views.peek('also B'), 'B');
});

test('an error is told beside the old answer, which is known for old, and the next change recovers', async () => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
  const { hook, show, answer, fail } = await screen('a');
  await fail('a', new Error('first'));
  assert.match(String(hook.current.error), /first/);
  await show('b');
  await answer('b', 'B');
  assert.deepStrictEqual(hook.current, { value: 'B', error: null, old: false });

  await show('c');
  await fail('c', new Error('later'));
  assert.deepStrictEqual([hook.current.value, hook.current.old], ['B', true]);
  assert.match(String(hook.current.error), /later/);
  await show('d');
  assert.strictEqual(hook.current.error, null);
  await answer('d', 'D');
  assert.deepStrictEqual(hook.current, { value: 'D', error: null, old: false });
});

test('an answer of another database is dropped without an error, and the change that brought it asks again', async () => {
  const { hook, asked, show, answer, fail } = await screen('first');
  await fail('first', new StaleBase());
  assert.deepStrictEqual(hook.current, { value: undefined, error: null, old: false });
  await show('a');
  await answer('a', 'A');
  await show('b');
  await fail('b', new StaleBase());
  assert.deepStrictEqual(hook.current, { value: 'A', error: null, old: true });

  await show('b of the new database');
  await answer('b of the new database', 'B');
  assert.deepStrictEqual([hook.current.value, asked], ['B', ['first', 'a', 'b', 'b of the new database']]);
});

test('what was handed to the screen is drawn in its first frame and still asked for', async () => {
  const views = new Answers();
  views.hand('a', 'part');
  const { hook, asked, answer } = await screen('a', views);
  assert.strictEqual(hook.renders[0].value, 'part');
  assert.deepStrictEqual(asked, ['a']);
  await answer('a', 'all');

  assert.strictEqual(hook.current.value, 'all');
});

test('a question that changes under the same screen draws what was handed for it in every render', async () => {
  const views = new Answers();
  const { hook, asked, show, answer } = await screen('a', views);
  await answer('a', 'A');
  views.hand('b', 'part of B');
  const before = hook.renders.length;
  await show('b');

  // Never the answer of the question before, which a screen about something else cannot draw.
  assert.deepStrictEqual([...new Set(hook.renders.slice(before).map((render) => render.value))], ['part of B']);
  assert.deepStrictEqual(asked, ['a', 'b']);
  await show('c');
  assert.strictEqual(hook.current.value, 'part of B');
});

test('asking nothing forgets the answer', async () => {
  const { hook, engine, asked, show, answer } = await screen('a');
  await answer('a', 'A');
  await show(null);
  assert.deepStrictEqual(hook.current, { value: undefined, error: null, old: false });
  // Not there in the views any more either, so the next question starts from a blank.
  await show('b');

  assert.strictEqual(hook.current.value, undefined);
  assert.deepStrictEqual([asked, engine.views.peek('a')], [['a', 'b'], 'A']);
});
