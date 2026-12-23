// What the app's update card says and offers in each phase of the update.
import type { UpdateState } from '../AppUpdateService.ts';

export interface UpdateStatus {
  key: string;
  params?: Record<string, string | number>;
  error: boolean;
  // The button of the card: look for an update, or install the downloaded one.
  action: 'check' | 'install';
  disabled: boolean;
  // Percentage of the download, null without one.
  pct: number | null;
}

export function updateStatus(u: UpdateState): UpdateStatus {
  const base = { error: false, action: 'check' as const, disabled: false, pct: null };
  switch (u.state) {
    case 'dev': return { ...base, key: 'appUpdate.dev', disabled: true };
    case 'checking': return { ...base, key: 'appUpdate.checking', disabled: true };
    case 'downloading': return { ...base, key: 'appUpdate.downloading', params: { pct: u.pct || 0 }, disabled: true, pct: u.pct || 0 };
    case 'downloaded': return { ...base, key: 'appUpdate.downloaded', params: { version: u.version ?? '' }, action: 'install' };
    case 'latest': return { ...base, key: 'appUpdate.latest' };
    case 'error': return { ...base, key: 'appUpdate.error', params: { error: u.error ?? '' }, error: true };
    default: return { ...base, key: 'appUpdate.idle' };
  }
}
