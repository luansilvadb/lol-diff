// The words for when a match happened.
import { test } from 'vitest';
import assert from 'node:assert';
import { agoLabel, clockTime, dayMonth, daysBetween, whenLabel } from '../../../src/features/matchHistory/historyDates.ts';

const at = (day: number, hour: number, minute = 0, month = 11, year = 2026) => new Date(year, month, day, hour, minute).getTime();
const t = (key: string, params?: Record<string, unknown>) => (params ? `${key}:${String(params.n)}` : key);
const now = at(23, 8);

test('days are calendar days', () => {
  assert.strictEqual(daysBetween(at(22, 23, 59), at(23, 0, 1)), 1);
  assert.strictEqual(daysBetween(at(23, 0, 1), now), 0);
});

test('today, yesterday and then the date', () => {
  assert.strictEqual(whenLabel(at(23, 7, 40), now, 'pt-BR', t), 'history.today, 07:40');
  assert.strictEqual(whenLabel(at(22, 23, 10), now, 'pt-BR', t), 'history.yesterday, 23:10');
  assert.strictEqual(whenLabel(at(21, 22, 5), now, 'pt-BR', t), '21 dez, 22:05');
  assert.strictEqual(dayMonth(at(5, 12, 0, 0, 2026), 'en-GB', now), '5 Jan');
  assert.strictEqual(dayMonth(at(31, 12, 0, 11, 2025), 'pt-BR', now), '31 dez 2025');
  assert.strictEqual(clockTime(at(23, 21, 4), 'pt-BR'), '21:04');
});

test('how long ago, in the largest unit that fits', () => {
  assert.strictEqual(agoLabel(now - 20_000, now, t), 'player.agoMinutes:1');
  assert.strictEqual(agoLabel(now - 40 * 60_000, now, t), 'player.agoMinutes:40');
  assert.strictEqual(agoLabel(now - 7 * 3_600_000, now, t), 'player.agoHours:7');
  assert.strictEqual(agoLabel(now - 25 * 3_600_000, now, t), 'player.agoDay:1');
  assert.strictEqual(agoLabel(now - 50 * 3_600_000, now, t), 'player.agoDays:2');
  assert.strictEqual(agoLabel(now + 5000, now, t), 'player.agoMinutes:1');
});
