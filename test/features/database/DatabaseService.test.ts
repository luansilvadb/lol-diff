// The database of a window: it follows Rust by itself and shows only the answer to its latest
// request.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import type { BaseAnswer } from '../../../src/core/data/types.ts';
import { DatabaseService } from '../../../src/features/database/DatabaseService.ts';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { answer, fakeSource, situation } from './fixtures.ts';

const patchAndName = (service: DatabaseService) => [service.data?.meta?.version, service.data?.champName('Ahri')];

test('the base is shown with its icons and champion names, and nothing while there is none', async () => {
  const none = new DatabaseService(new I18nService(), fakeSource(() => null).source);
  await none.load('en');
  assert.strictEqual(none.data, null);

  const i18n = new I18nService();
  const service = new DatabaseService(i18n, fakeSource(() => answer('16.1.1', 'Raposa', 4)).source);
  await service.load('pt-BR');
  assert.deepStrictEqual(patchAndName(service), ['16.1.1', 'Raposa']);
  assert.strictEqual(service.data?.asset('img/champion/Ahri.png'), 'C:\\base/img/champion/Ahri.png?v=4');
  assert.deepStrictEqual(service.data?.db.runes, { trees: [], shards: [] });
});

test('a new base is read in both windows without being asked for', async () => {
  let current = answer('16.1.1');
  const rust = fakeSource(() => current);
  // The main window and the widget each have their own service over the same events.
  const windows = [new DatabaseService(new I18nService(), rust.source), new DatabaseService(new I18nService(), rust.source)];
  await Promise.all(windows.map((service) => service.load('en')));
  const first = windows.map((service) => service.data);

  current = answer('16.2.1', 'Nine Tails', 2);
  rust.change();

  await vi.waitFor(() => windows.forEach((service) => assert.deepStrictEqual(patchAndName(service), ['16.2.1', 'Nine Tails'])));
  windows.forEach((service, i) => assert.ok(service.data!.version > first[i]!.version));
});

test('an answer that arrives after a newer request is dropped', async () => {
  const pending: ((value: BaseAnswer) => void)[] = [];
  const rust = fakeSource();
  const source = { ...rust.source, load: () => new Promise<BaseAnswer>((resolve) => { pending.push(resolve); }) };
  const service = new DatabaseService(new I18nService(), source);
  let waited = false;
  const first = service.load('pt-BR').then(() => { waited = true; });
  await vi.waitFor(() => assert.strictEqual(pending.length, 1));
  // The language and the base change while the first answer is still on its way.
  const second = service.load('en');
  rust.change();
  await vi.waitFor(() => assert.strictEqual(pending.length, 3));

  pending[2](answer('16.2.1', 'latest'));
  pending[0](answer('16.1.1', 'first'));
  await new Promise((resolve) => setTimeout(resolve, 0));
  pending[1](answer('16.1.1', 'second'));
  await Promise.all([first, second]);

  assert.deepStrictEqual(patchAndName(service), ['16.2.1', 'latest']);
  assert.ok(waited);
});

test('who waited for an older request waits for the newer one', async () => {
  const pending: ((value: BaseAnswer) => void)[] = [];
  const source = { ...fakeSource().source, load: () => new Promise<BaseAnswer>((resolve) => { pending.push(resolve); }) };
  const service = new DatabaseService(new I18nService(), source);
  let shownWhenDone: string | undefined;
  const first = service.load('pt-BR').then(() => { shownWhenDone = service.data?.meta?.version; });
  await vi.waitFor(() => assert.strictEqual(pending.length, 1));
  void service.load('en');
  await vi.waitFor(() => assert.strictEqual(pending.length, 2));

  pending[0](answer('16.1.1'));
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.strictEqual(shownWhenDone, undefined);
  pending[1](answer('16.2.1'));
  await first;

  assert.strictEqual(shownWhenDone, '16.2.1');
});

test('a base that cannot be read leaves what is on screen', async () => {
  const error = vi.spyOn(console, 'error').mockImplementation(() => {});
  let broken = false;
  const rust = fakeSource(() => { if (broken) throw new Error('unreadable'); return answer('16.1.1'); });
  const service = new DatabaseService(new I18nService(), rust.source);
  await service.load('en');

  broken = true;
  rust.change();

  await vi.waitFor(() => assert.strictEqual(error.mock.calls.length, 1));
  assert.strictEqual(service.data?.meta?.version, '16.1.1');
  error.mockRestore();
});

test('the situation follows the events, which are newer than the first answer', async () => {
  const rust = fakeSource();
  const service = new DatabaseService(new I18nService(), rust.source);
  await service.load('en');
  assert.deepStrictEqual(service.store.get().situation, situation('16.1.1'));

  rust.tell(situation('16.2.1'));
  assert.deepStrictEqual(service.store.get().situation, situation('16.2.1'));

  const early = fakeSource();
  const source = { ...early.source, status: async () => { early.tell(situation('16.3.1')); return situation('16.1.1'); } };
  const late = new DatabaseService(new I18nService(), source);
  await late.load('en');
  assert.deepStrictEqual(late.store.get().situation, situation('16.3.1'));
});
