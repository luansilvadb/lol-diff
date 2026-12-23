import { describe, expect, it } from 'vitest';
import type { DbMeta } from '../../../src/core/data/types';
import { databaseCard } from '../../../src/features/settings/databaseCard';

const meta = { version: '16.24.1', builtAt: '2026-12-22T10:00:00Z', champions: 173, items: 214 } as DbMeta;
const date = () => '22/12/2026';
const input = { meta, job: { kind: 'info' as const }, progress: null, date };
const keys = (card: ReturnType<typeof databaseCard>) => card.actions.map((a) => [a.key, a.primary, a.disabled]);

describe('databaseCard', () => {
  it('shows what the database holds', () => {
    const card = databaseCard(input);
    expect(card.title).toEqual({ key: 'status.patch', params: { version: '16.24.1' } });
    expect(card.status).toEqual({ key: 'settings.dataInfo', params: { champions: 173, items: 214, date: '22/12/2026' } });
    expect(keys(card)).toEqual([['settings.downloadAgain', false, false], ['settings.checkUpdate', false, false]]);
    expect(card.pct).toBeNull();
  });

  it('puts the download first without a database', () => {
    const card = databaseCard({ ...input, meta: null });
    expect(card.title).toEqual({ key: 'settings.noData' });
    expect(card.status).toEqual({ key: 'settings.noDataHint' });
    expect(keys(card)).toEqual([['settings.download', true, false]]);
  });

  it('follows the progress of a download, whoever started it', () => {
    const card = databaseCard({ ...input, progress: { key: 'update.icons', params: { done: 3, total: 10 }, pct: 70 } });
    expect(card.status).toEqual({ key: 'update.icons', params: { done: 3, total: 10 } });
    expect(card.pct).toBe(70);
    expect(card.actions.every((a) => a.disabled)).toBe(true);
  });

  it('says a download started before the first progress', () => {
    const card = databaseCard({ ...input, job: { kind: 'downloading' } });
    expect(card.status).toEqual({ key: 'update.versions' });
    expect(card.pct).toBe(0);
  });

  it('offers a newer patch as the main action', () => {
    const card = databaseCard({ ...input, job: { kind: 'outdated', latest: '16.25.1' } });
    expect(card.status).toEqual({ key: 'settings.outdated', params: { latest: '16.25.1' } });
    expect(keys(card)).toEqual([['settings.downloadNew', true, false], ['settings.checkUpdate', false, false]]);
  });

  it('shows the error of a failed request', () => {
    const card = databaseCard({ ...input, meta: null, job: { kind: 'failed', error: 'HTTP 503' } });
    expect(card.status).toEqual({ key: 'update.failed', params: { error: 'HTTP 503' } });
    expect(card.error).toBe(true);
    expect(keys(card)).toEqual([['settings.download', true, false]]);
  });
});
