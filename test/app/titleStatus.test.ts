import { describe, expect, it } from 'vitest';
import { accountText, gamePhaseText } from '../../src/app/titleStatus';
import type { ClientState } from '../../src/features/client';
import type { GameMode } from '../../src/core/lcu/types';

const t = (key: string) => key;

const mode = (key: string, supported = true): GameMode =>
  ({ queueId: 0, key, supported, recorded: false, rankedQueue: 'RANKED_SOLO_5x5' });

const client = (change: Partial<ClientState> = {}): ClientState =>
  ({ lcu: { connected: true }, phase: 'Lobby', mode: null, draft: null, roster: null, ...change });

describe('gamePhaseText', () => {
  it('names the phase of a connected client and nothing otherwise', () => {
    expect(gamePhaseText(client(), false, t)).toBe('phase.Lobby');
    expect(gamePhaseText(client({ phase: 'None' }), false, t)).toBe('');
    expect(gamePhaseText(client({ phase: '' }), false, t)).toBe('');
    expect(gamePhaseText(client({ lcu: { connected: false } }), false, t)).toBe('');
  });

  it('prefers the phase of the champion select', () => {
    const draft = { phase: 'BanPick' } as ClientState['draft'];

    expect(gamePhaseText(client({ draft }), false, t)).toBe('phase.BanPick');
  });

  it('says it is the demo, connected or not', () => {
    expect(gamePhaseText(client({ lcu: { connected: false } }), true, t)).toBe('demo.pill');
  });

  it('adds the modes worth naming and the unsupported ones', () => {
    expect(gamePhaseText(client({ mode: mode('practice') }), false, t)).toBe('phase.Lobby · mode.practice');
    expect(gamePhaseText(client({ mode: mode('custom') }), false, t)).toBe('phase.Lobby · mode.custom');
    expect(gamePhaseText(client({ mode: mode('ranked') }), false, t)).toBe('phase.Lobby');
    expect(gamePhaseText(client({ mode: mode('practice', false) }), false, t)).toBe('phase.Lobby · mode.unsupportedShort');
  });

  it('names no mode without a phase', () => {
    expect(gamePhaseText(client({ phase: 'None', mode: mode('custom') }), false, t)).toBe('');
  });
});

describe('accountText', () => {
  it('writes the name with its tag line', () => {
    expect(accountText({ gameName: 'Ahri', tagLine: 'BR1' })).toBe('Ahri#BR1');
    expect(accountText({ gameName: 'Ahri', tagLine: '' })).toBe('Ahri');
  });

  it('is empty without an account or a name', () => {
    expect(accountText(null)).toBe('');
    expect(accountText({ gameName: '', tagLine: 'BR1' })).toBe('');
  });
});
