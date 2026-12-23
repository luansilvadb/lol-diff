// The post-game figures as text.
import { test } from 'vitest';
import assert from 'node:assert';
import { fmtInt, fmtLead, objectivesText, slashKda } from '../../../src/features/matchHistory/postGameText.ts';

test('figures', () => {
  assert.strictEqual(fmtInt(12345.6, 'pt-BR'), '12.346');
  assert.strictEqual(fmtLead(2350, 'pt-BR'), '+2.350');
  assert.strictEqual(fmtLead(-90, 'en'), '−90');
  assert.strictEqual(fmtLead(0, 'en'), '0');
  assert.strictEqual(slashKda({ k: 6, d: 3, a: 2 }), '6/3/2');
});

test('objectives leave out what a team did not take, except kills', () => {
  const t = (key: string, params?: Record<string, unknown>) => `${key.replace('postgame.', '')}:${String(params?.n)}`;
  assert.strictEqual(objectivesText({ kills: 0, dragons: 3, barons: 1, towers: 0 }, t), 'kills:0, dragons:3, barons1:1');
});
