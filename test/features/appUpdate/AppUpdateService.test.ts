// The update flow without Tauri: a fake adapter stands in for the Rust commands.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import { AppUpdateService } from '../../../src/features/appUpdate/AppUpdateService.ts';
import type { UpdaterAdapter } from '../../../src/platform/index.ts';
import { fixture } from '../../helpers.ts';

function fakeUpdater(overrides: Partial<UpdaterAdapter> = {}) {
  const calls: string[] = [];
  const adapter = fixture<UpdaterAdapter>({
    check: async () => { calls.push('check'); return { version: '2.0.0' }; },
    download: async (onProgress: (pct: number) => void) => { calls.push('download'); onProgress(40); },
    install: async () => { calls.push('install'); },
    ...overrides,
  });
  return { adapter, calls };
}

test('a newer version is downloaded without asking, and nothing is installed', async () => {
  const { adapter, calls } = fakeUpdater();
  const service = new AppUpdateService(adapter, true);
  const phases: string[] = [];
  service.store.subscribe(() => { const u = service.store.get(); phases.push(`${u.state} ${u.pct ?? '-'}`); });

  await service.check();

  assert.deepStrictEqual(calls, ['check', 'download']);
  assert.deepStrictEqual(phases, ['checking -', 'downloading 0', 'downloading 40', 'downloaded 40']);
  assert.strictEqual(service.store.get().version, '2.0.0');
});

test('the latest version downloads nothing', async () => {
  const { adapter, calls } = fakeUpdater({ check: async () => null });
  const service = new AppUpdateService(adapter, true);

  await service.check();

  assert.deepStrictEqual(calls, []);
  assert.strictEqual(service.store.get().state, 'latest');
});

test('a failed check or download becomes the error state', async () => {
  for (const failing of ['check', 'download'] as const) {
    const { adapter } = fakeUpdater({ [failing]: async () => { throw new Error(`${failing} failed`); } });
    const service = new AppUpdateService(adapter, true);

    await service.check();

    assert.strictEqual(service.store.get().state, 'error');
    assert.strictEqual(service.store.get().error, `${failing} failed`);
  }
});

test('a second check during a download does not start another one', async () => {
  let finish = () => {};
  let downloads = 0;
  const { adapter } = fakeUpdater({ download: () => new Promise<void>((resolve) => { downloads++; finish = resolve; }) });
  const service = new AppUpdateService(adapter, true);

  const first = service.check();
  await vi.waitFor(() => assert.strictEqual(downloads, 1));
  await service.check();
  finish();
  await first;

  assert.strictEqual(downloads, 1);
  assert.strictEqual(service.store.get().state, 'downloaded');
});

test('progress arriving after the download does not undo it', async () => {
  let progress = (_pct: number) => {};
  const { adapter } = fakeUpdater({ download: async (onProgress) => { progress = onProgress; } });
  const service = new AppUpdateService(adapter, true);

  await service.check();
  progress(99);

  assert.strictEqual(service.store.get().state, 'downloaded');
});

test('it checks by itself a few seconds after start', async () => {
  vi.useFakeTimers();
  try {
    const { adapter, calls } = fakeUpdater();
    new AppUpdateService(adapter, true).start();

    await vi.advanceTimersByTimeAsync(5000);

    assert.deepStrictEqual(calls, ['check', 'download']);
  } finally {
    vi.useRealTimers();
  }
});

test('nothing happens in development', async () => {
  vi.useFakeTimers();
  try {
    const { adapter, calls } = fakeUpdater();
    const service = new AppUpdateService(adapter, false);

    service.start();
    await vi.advanceTimersByTimeAsync(60_000);
    await service.check();

    assert.deepStrictEqual(calls, []);
    assert.strictEqual(service.store.get().state, 'dev');
  } finally {
    vi.useRealTimers();
  }
});
