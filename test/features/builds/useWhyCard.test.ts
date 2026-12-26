// A "?" card while it is worked out, once it is, and when it cannot be.
import { afterEach, test, vi } from 'vitest';
import assert from 'node:assert';
import { act } from 'react';
import type { WhyCard, WhyRequest } from '../../../src/core/recommendation/generatedTypes.ts';
import { EngineService } from '../../../src/features/builds/EngineService.ts';
import { useWhyCard } from '../../../src/features/builds/hooks/useWhyCard.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { fixture } from '../../helpers.ts';
import { deferred, renderHook } from '../../renderHook.ts';

afterEach(() => { vi.restoreAllMocks(); });

const card = (known: boolean) => fixture<WhyCard>({ known });
const request = fixture<WhyRequest>({ order: [1], item: 1 });

async function open(first: WhyCard) {
  const whole = deferred<WhyCard>();
  const why = async (_request: WhyRequest, show: (card: WhyCard) => void) => { show(first); return whole.promise; };
  const registry = new ServiceRegistry();
  registry.add(EngineService, fixture<EngineService>({ why }));
  const hook = await renderHook(() => useWhyCard(request), registry);
  return { hook, settle: (end: () => void) => act(async () => end()), whole };
}

test('what is known is there at once, unlit if it is nothing, and then all of it', async () => {
  const { hook, whole, settle } = await open(card(false));
  assert.deepStrictEqual(hook.current, { card: card(false), stage: 'working' });
  await settle(() => whole.resolve(card(true)));

  assert.deepStrictEqual(hook.current, { card: card(true), stage: 'done' });
});

test('a failure keeps what the recommendation had said, and says so when it had said nothing', async () => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
  const told = await open(card(true));
  await told.settle(() => told.whole.reject(new Error('no answer')));
  assert.deepStrictEqual(told.hook.current, { card: card(true), stage: 'done' });

  const blank = await open(card(false));
  await blank.settle(() => blank.whole.reject(new Error('no answer')));
  assert.strictEqual(blank.hook.current.stage, 'failed');
});
