// The drawing of a "?" card says what the engine measured, and nothing else.
import { test } from 'vitest';
import assert from 'node:assert';
import type { WhyCard } from '../../../src/core/recommendation/generatedTypes.ts';
import { drawWhy, LITTLE } from '../../../src/features/builds/whyGraph.ts';
import { fixture } from '../../helpers.ts';

const card = (values: Partial<WhyCard>) => fixture<WhyCard>({ known: true, factors: [], fights: [0.1, 0.02, 0.88], parts: [], because: [], second: null, ...values });
type Fights = [number, number, number];
const factor = (champion: string, weight: number, fights: Fights = [0, 0, 0]) => ({ kind: 'enemy' as const, champion, weight, fights });
const part = (item: number, weight: number, fights: Fights = [0, 0, 0]) => ({ item, effect: null, place: null, weight, fights });

test('what weighed is lit, and what hardly counted is not', () => {
  const { factors, fights, parts } = drawWhy(card({ factors: [factor('Zed', 0.7), factor('Lulu', LITTLE / 2)], parts: [part(1, LITTLE), part(2, 0)] }));

  assert.deepStrictEqual(factors.map((at) => at.lit), [true, false]);
  assert.deepStrictEqual(fights.map((at) => [at.of, at.lit]), [['lane', true], ['encounter', false], ['team', true]]);
  assert.deepStrictEqual(parts.map((at) => at.lit), [true, false]);
});

test('every factor meets every fight and every fight every part, as thick as the engine measured the two together', () => {
  // Zed weighs a lot, and so do the team fights: just not in one another.
  const factors = [factor('Zed', 0.4, [0.08, 0.3, 0.02]), factor('Lulu', 0.01, [0, 0, 0.01])];
  const { lines } = drawWhy(card({ factors, parts: [part(1, 0.6, [0.1, 0, 0.5]), part(2, 0.4, [0, 0.02, 0.38])] }));

  assert.strictEqual(lines.length, 2 * 3 + 3 * 2);
  const line = (key: string) => lines.find((at) => at.key === key);
  assert.deepStrictEqual(['m0-0', 'm0-1', 'm0-2', 'm1-2'].map((key) => line(key)?.weight), [0.08, 0.3, 0.02, 0.01]);
  assert.deepStrictEqual(['i0-0', 'i1-0', 'i2-0', 'i1-1', 'i2-1'].map((key) => line(key)?.weight), [0.1, 0, 0.5, 0.02, 0.38]);
  assert.deepStrictEqual([line('m0-1')?.lit, line('m0-2')?.lit], [true, false]);
  // The heavier are drawn last, over the others.
  assert.deepStrictEqual(lines.map((line) => line.weight), lines.map((line) => line.weight).sort((a, b) => a - b));
});

test('nothing is lit before it is known, and a long column has room for each name', () => {
  const blank = card({ known: false, fights: [0, 0, 0], factors: Array.from({ length: 8 }, (_, i) => factor(`C${i}`, 0)), parts: [part(1, 0)] });
  const { factors, fights, parts, lines, height } = drawWhy(blank);

  assert.ok([...factors, ...fights, ...parts, ...lines].every((of) => !of.lit));
  assert.ok(factors.slice(1).every((at, i) => ((at.y - factors[i].y) / 100) * height >= 32));
  assert.ok(factors[0].y > 0 && factors[7].y < 100);
});
