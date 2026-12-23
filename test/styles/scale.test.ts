// Letters and spaces come from one short scale, so that neighbours line up and nothing is almost the
// size of something else. A screen's giant title and what is measured from its content are set with
// a function (clamp, calc), which this leaves alone.
import { test } from 'vitest';
import assert from 'node:assert';
import { sheets } from './sheets.ts';

const LETTERS = [12, 13, 15, 20, 28, 44, 56];
// The title bar is the same in all the author's apps, and the in-game widget still has its own sizes.
const OWN = ['shared/ui/titlebar/titlebar.css', 'styles/overlay.css'];
const screens = sheets.filter((s) => !OWN.includes(s.name));
// Up to 2px are optical corrections, not spaces.
const SPACES = [0, 1, 2, 4, 8, 12, 16, 24, 32];
const WEIGHTS = ['400', '650', '850', 'inherit'];

const withoutFunctions = (value: string): string => {
  const outer = value.replace(/[\w-]*\([^()]*\)/g, '');
  return outer === value ? value : withoutFunctions(outer);
};
const pixels = (value: string) => (withoutFunctions(value).match(/(?<![\w.-])-?\d+(?:\.\d+)?(?=px)/g) ?? []).map((n) => Math.abs(Number(n)));

const off = (property: string, allowed: number[]) => screens.flatMap((s) => [...s.css.matchAll(new RegExp(`(?<=[\\s;{])${property}:\\s*([^;}]+)`, 'g'))]
  .filter((m) => pixels(m[1]).some((n) => !allowed.includes(n))).map((m) => `${s.name}: ${m[0]}`));

test('every letter has a size of the scale', () => {
  assert.deepStrictEqual(off('font-size', LETTERS), []);
});

test('every gap, padding and margin is a space of the scale', () => {
  assert.deepStrictEqual(off('(?:(?:row-|column-)?gap|padding(?:-\\w+)*|margin(?:-\\w+)*)', SPACES), []);
});

test('there are three weights', () => {
  const others = screens.flatMap((s) => [...s.css.matchAll(/font-weight:\s*([^;}]+)/g)].filter((m) => !WEIGHTS.includes(m[1].trim())).map((m) => `${s.name}: ${m[0]}`));

  assert.deepStrictEqual(others, []);
});
