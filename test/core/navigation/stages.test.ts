// Which step of a match is going on, and where the "Now" section leads.
import { test } from 'vitest';
import assert from 'node:assert';
import { activity, happeningStage, nowStage, type MatchSignals } from '../../../src/core/navigation/stages.ts';

const idle: MatchSignals = { phase: 'None', supported: true, draft: false, playing: false, demo: false };
const signals = (s: Partial<MatchSignals>): MatchSignals => ({ ...idle, ...s });

test('a running match leads to In game, a loading one to Pre-game, champion select to Draft', () => {
  assert.strictEqual(nowStage(signals({ phase: 'InProgress', playing: true }), 'draft'), 'live');
  assert.strictEqual(nowStage(signals({ phase: 'GameStart' }), 'draft'), 'loading');
  assert.strictEqual(nowStage(signals({ phase: 'InProgress' }), 'draft'), 'loading');
  assert.strictEqual(nowStage(signals({ phase: 'ChampSelect' }), 'postgame'), 'draft');
  assert.strictEqual(nowStage(signals({ draft: true }), 'postgame'), 'draft');
});

test('with nothing going on it leads to the step last seen', () => {
  for (const last of ['draft', 'loading', 'live', 'postgame'] as const) assert.strictEqual(nowStage(idle, last), last);
  assert.strictEqual(happeningStage(signals({ phase: 'Lobby' })), null);
  assert.strictEqual(happeningStage(signals({ phase: 'EndOfGame' })), null);
});

test('modes the app does not follow have neither draft nor loading screen', () => {
  assert.strictEqual(happeningStage(signals({ phase: 'ChampSelect', supported: false })), null);
  assert.strictEqual(happeningStage(signals({ phase: 'InProgress', supported: false })), null);
});

test('a simulated match is shown when nothing real goes on, and never announced', () => {
  assert.strictEqual(happeningStage(signals({ playing: true, demo: true })), 'live');
  assert.strictEqual(happeningStage(signals({ playing: true, demo: true, phase: 'ChampSelect' })), 'draft');
  assert.strictEqual(activity(signals({ playing: true, demo: true })), null);
});

test('the sidebar dot tells a draft from a match', () => {
  assert.strictEqual(activity(signals({ draft: true })), 'draft');
  assert.strictEqual(activity(signals({ phase: 'InProgress' })), 'match');
  assert.strictEqual(activity(signals({ phase: 'InProgress', playing: true })), 'match');
  assert.strictEqual(activity(idle), null);
});
