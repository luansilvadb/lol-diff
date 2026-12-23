// The screen changes the app makes by itself along a match.
import { test } from 'vitest';
import assert from 'node:assert';
import { followMatch, type AutoNavSettings, type Seen } from '../../../src/core/navigation/autoNavigation.ts';
import type { MatchSignals } from '../../../src/core/navigation/stages.ts';

const idle: MatchSignals = { phase: 'None', supported: true, draft: false, playing: false, demo: false };
const select: Partial<MatchSignals> = { phase: 'ChampSelect', draft: true };
const starting: Partial<MatchSignals> = { phase: 'GameStart' };
const playing: Partial<MatchSignals> = { phase: 'InProgress', playing: true };
const over: Partial<MatchSignals> = { phase: 'EndOfGame' };
const both: AutoNavSettings = { autoOpenDraft: true, autoOpenLive: true };

// A player on `view` going through the signals; returns where they were after each one.
function walk(steps: Partial<MatchSignals>[], view = 'draft', settings = both, seen: Seen | null = null) {
  return steps.map((step) => {
    const next = followMatch(seen, { ...idle, ...step }, view, settings);
    seen = next.seen;
    view = next.go ?? view;
    return view;
  });
}

test('a whole match goes Draft, Pre-game, In game, Post-game', () => {
  assert.deepStrictEqual(walk([{}, select, starting, { phase: 'InProgress' }, playing, over]),
    ['draft', 'draft', 'loading', 'loading', 'live', 'postgame']);
});

test('champion select and the game data open their screen from anywhere', () => {
  assert.deepStrictEqual(walk([{}, select], 'history'), ['history', 'draft']);
  assert.deepStrictEqual(walk([{}, playing], 'settings'), ['settings', 'live']);
});

test('the loading screen and the end only move someone on the previous step', () => {
  assert.deepStrictEqual(walk([{}, starting], 'items'), ['items', 'items']);
  assert.deepStrictEqual(walk([{}, playing]).at(-1), 'live');
  const away = followMatch({ champSelect: false, loading: false, playing: true, realMatch: true }, { ...idle, ...over }, 'history', both);
  assert.strictEqual(away.go, null);
});

test('the end of the match is told apart from a dropped connection', () => {
  const reconnect: Partial<MatchSignals> = { phase: 'Reconnect' };
  assert.deepStrictEqual(walk([{}, playing, reconnect, { phase: 'InProgress' }]), ['draft', 'live', 'live', 'live']);
  assert.deepStrictEqual(walk([{}, playing, reconnect, over]).at(-1), 'postgame');
});

test('the order in which data and phase arrive does not matter', () => {
  // The data stops first, the phase follows.
  assert.deepStrictEqual(walk([{}, playing, { phase: 'InProgress' }, over]), ['draft', 'live', 'live', 'postgame']);
  // The phase moves first, the data stops after it.
  assert.deepStrictEqual(walk([{}, playing, { phase: 'WaitingForStats', playing: true }, over]), ['draft', 'live', 'live', 'postgame']);
});

test('a simulated match never leads to Post-game', () => {
  const demo: Partial<MatchSignals> = { playing: true, demo: true };
  assert.deepStrictEqual(walk([{}, demo, { demo: true }, {}], 'live'), ['live', 'live', 'live', 'live']);
});

test('with the options off nothing moves', () => {
  const off = { autoOpenDraft: false, autoOpenLive: false };
  assert.deepStrictEqual(walk([{}, select, starting, playing, over], 'history', off), Array(5).fill('history'));
  assert.deepStrictEqual(walk([{}, select, starting, playing], 'draft', { autoOpenDraft: true, autoOpenLive: false }), Array(4).fill('draft'));
  assert.deepStrictEqual(walk([{}, select], 'history', { autoOpenDraft: false, autoOpenLive: true }), ['history', 'history']);
});

test('at launch it opens whatever is going on', () => {
  assert.deepStrictEqual(walk([select]), ['draft']);
  assert.deepStrictEqual(walk([starting]), ['loading']);
  assert.deepStrictEqual(walk([playing]), ['live']);
  assert.deepStrictEqual(walk([over]), ['draft']);
});

test('modes the app does not follow move nothing', () => {
  const aram = { supported: false };
  assert.deepStrictEqual(walk([{}, { ...select, ...aram }, { ...starting, ...aram }]), ['draft', 'draft', 'draft']);
});
