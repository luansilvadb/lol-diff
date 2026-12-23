// What the game data card says and offers, from the database in use, the last request and the
// progress of a download.
import type { Progress } from '../../core/data/builder/buildDatabase.ts';
import type { DbMeta } from '../../core/data/types.ts';
import type { DatabaseStatus } from './databaseJob.ts';

export interface Text { key: string; params?: Record<string, string | number> }

export interface CardAction extends Text { kind: 'check' | 'download'; primary: boolean; disabled: boolean }

export interface DatabaseCardModel {
  title: Text;
  status: Text;
  error: boolean;
  actions: CardAction[];
  // Percentage of the download, null without one.
  pct: number | null;
}

interface Input { meta: DbMeta | null; job: DatabaseStatus; progress: Progress | null; date: (iso: string) => string }

function statusOf({ meta, job, progress, date }: Input): Text {
  if (progress) return { key: progress.key, params: progress.params };
  if (job.kind === 'downloading' || job.kind === 'checking') return { key: 'update.versions' };
  if (job.kind === 'failed') return { key: 'update.failed', params: { error: job.error } };
  if (!meta) return { key: 'settings.noDataHint' };
  if (job.kind === 'upToDate') return { key: 'settings.upToDate' };
  if (job.kind === 'outdated') return { key: 'settings.outdated', params: { latest: job.latest } };
  if (job.kind === 'updated') return { key: 'settings.dataUpdated' };
  return { key: 'settings.dataInfo', params: { champions: meta.champions, items: meta.items, date: date(meta.builtAt) } };
}

export function databaseCard(input: Input): DatabaseCardModel {
  const { meta, job, progress } = input;
  const downloading = !!progress || job.kind === 'downloading';
  const disabled = downloading || job.kind === 'checking';
  const action = (kind: CardAction['kind'], key: string, primary = false): CardAction => ({ kind, key, primary, disabled });
  const check = action('check', 'settings.checkUpdate');
  let actions = [action('download', 'settings.downloadAgain'), check];
  if (!meta) actions = [action('download', 'settings.download', true)];
  else if (job.kind === 'outdated') actions = [action('download', 'settings.downloadNew', true), check];
  return {
    title: meta ? { key: 'status.patch', params: { version: meta.version } } : { key: 'settings.noData' },
    status: statusOf(input),
    error: !progress && job.kind === 'failed',
    actions,
    pct: downloading ? progress?.pct ?? 0 : null,
  };
}
