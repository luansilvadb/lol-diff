import { describe, expect, it, vi } from 'vitest';
import { DatabaseJob, type JobDatabase } from '../../../src/features/settings/databaseJob';

const database = (over: Partial<JobDatabase> = {}): JobDatabase => ({
  checkUpdate: vi.fn(async () => ({ latest: '16.25.1', outdated: false })),
  update: vi.fn(async () => {}),
  ...over,
});

describe('DatabaseJob', () => {
  it('tells whether there is a newer patch', async () => {
    const current = new DatabaseJob(database());
    await current.check();
    expect(current.store.get().status).toEqual({ kind: 'upToDate' });

    const old = new DatabaseJob(database({ checkUpdate: async () => ({ latest: '16.25.1', outdated: true }) }));
    await old.check();
    expect(old.store.get().status).toEqual({ kind: 'outdated', latest: '16.25.1' });
  });

  it('downloads in the chosen language and reports the end', async () => {
    const db = database();
    const job = new DatabaseJob(db);
    const done = job.download('en');
    expect(job.store.get().status).toEqual({ kind: 'downloading' });
    await done;
    expect(db.update).toHaveBeenCalledWith('en');
    expect(job.store.get().status).toEqual({ kind: 'updated' });
  });

  it('keeps the error of a failed request and lets it be tried again', async () => {
    const update = vi.fn().mockRejectedValueOnce(new Error('HTTP 503')).mockResolvedValueOnce(undefined);
    const job = new DatabaseJob(database({ update }));
    await job.download('pt-BR');
    expect(job.store.get().status).toEqual({ kind: 'failed', error: 'HTTP 503' });
    await job.download('pt-BR');
    expect(job.store.get().status).toEqual({ kind: 'updated' });
  });

  it('refuses a second request while one runs', async () => {
    let finish = () => {};
    const db = database({ update: vi.fn(() => new Promise<void>((resolve) => { finish = resolve; })) });
    const job = new DatabaseJob(db);
    const first = job.download('pt-BR');
    await job.download('pt-BR');
    await job.check();
    finish();
    await first;
    expect(db.update).toHaveBeenCalledTimes(1);
    expect(db.checkUpdate).not.toHaveBeenCalled();
  });
});
