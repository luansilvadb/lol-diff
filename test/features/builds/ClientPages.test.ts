// The client's recommended rune pages: read once per champion and role, and a failed read is
// said and not kept.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import { ClientPages } from '../../../src/features/builds/ClientPages.ts';
import type { ClientService } from '../../../src/features/client/index.ts';
import { fixture } from '../../helpers.ts';
import { deferred } from '../../renderHook.ts';
import { CLIENT_PAGE, WANTED } from './fakeEngine.ts';

function setup() {
  const client = { connected: true, lcu: { get: vi.fn(async (): Promise<unknown> => [CLIENT_PAGE]) } };
  return { client, pages: new ClientPages(fixture<ClientService>(client)) };
}

test('pages read are sent with the next question; without a client none are', async () => {
  const { client, pages } = setup();
  assert.deepStrictEqual(pages.of(WANTED.championKey), {});

  const read = await pages.read(WANTED);
  assert.deepStrictEqual([read.failed, read.pages?.MIDDLE.length, pages.of(WANTED.championKey)?.MIDDLE.length], [false, 1, 1]);
  client.connected = false;
  assert.strictEqual(pages.of(WANTED.championKey), null);
});

test('a failed read sends no page for the role, says so and is tried again', async () => {
  const { client, pages } = setup();
  client.lcu.get.mockRejectedValueOnce(new Error('404'));

  assert.deepStrictEqual(await pages.read(WANTED), { pages: { MIDDLE: [] }, failed: true });
  assert.deepStrictEqual(pages.of(WANTED.championKey), {});
  assert.strictEqual((await pages.read(WANTED)).failed, false);
  assert.strictEqual(client.lcu.get.mock.calls.length, 2);
});

test('reads of the same pages at the same time are one', async () => {
  const { client, pages } = setup();
  const answer = deferred<unknown>();
  client.lcu.get.mockReturnValue(answer.promise);
  const both = Promise.all([pages.read(WANTED), pages.read(WANTED)]);
  answer.resolve([CLIENT_PAGE]);
  await both;

  assert.strictEqual(client.lcu.get.mock.calls.length, 1);
});
