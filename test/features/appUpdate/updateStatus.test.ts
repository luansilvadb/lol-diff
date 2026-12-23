import { describe, expect, it } from 'vitest';
import type { UpdateState } from '../../../src/features/appUpdate/AppUpdateService';
import { updateStatus } from '../../../src/features/appUpdate/components/updateStatus';

const of = (state: UpdateState['state'], over: Partial<UpdateState> = {}) =>
  updateStatus({ state, ...over });

describe('updateStatus', () => {
  it('offers to look for an update when nothing is pending', () => {
    expect(of('idle')).toMatchObject({ key: 'appUpdate.idle', action: 'check', disabled: false, pct: null });
    expect(of('latest')).toMatchObject({ key: 'appUpdate.latest', disabled: false });
  });

  it('holds the button while looking or downloading, with the progress', () => {
    expect(of('checking')).toMatchObject({ key: 'appUpdate.checking', disabled: true });
    expect(of('downloading', { pct: 45 })).toMatchObject({ key: 'appUpdate.downloading', params: { pct: 45 }, disabled: true, pct: 45 });
    expect(of('downloading')).toMatchObject({ pct: 0 });
  });

  it('offers to install a downloaded version', () => {
    expect(of('downloaded', { version: '0.18.0' })).toMatchObject({ key: 'appUpdate.downloaded', params: { version: '0.18.0' }, action: 'install' });
  });

  it('shows the error and lets it be tried again', () => {
    expect(of('error', { error: 'offline' })).toMatchObject({ key: 'appUpdate.error', params: { error: 'offline' }, error: true, action: 'check', disabled: false });
  });

  it('is off in development', () => {
    expect(of('dev')).toMatchObject({ key: 'appUpdate.dev', disabled: true });
  });
});
