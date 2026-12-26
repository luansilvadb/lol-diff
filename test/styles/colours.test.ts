// The palette lives in one place: a sheet that writes its own colour drifts from the others the next
// time the tokens change, and a token that does not exist fails silently in the browser.
import { test } from 'vitest';
import assert from 'node:assert';
import { sheets } from './sheets.ts';

// Ranks have the colours of the game, and the window's close button those of Windows.
const OWN_COLOURS = ['styles/tokens.css', 'styles/rank-badge.css', 'shared/ui/titlebar/titlebar.css'];

test('only the tokens write colours', () => {
  const loose = sheets.filter((s) => !OWN_COLOURS.includes(s.name))
    .flatMap((s) => (s.css.match(/#[0-9a-f]{3,8}\b|\b(?:rgb|hsl)a?\(\s*\d[^)]*\)/gi) ?? []).map((colour) => `${s.name}: ${colour}`));

  assert.deepStrictEqual(loose, []);
});

test('every token a sheet uses is defined', () => {
  const defined = new Set(sheets.flatMap((s) => s.css.match(/--[\w-]+(?=\s*:)/g) ?? []));
  // Set by a component on the element itself.
  for (const name of ['--w-alpha', '--steps', '--lanes', '--fill', '--sample-scale', '--weight', '--height']) defined.add(name);
  const unknown = sheets.flatMap((s) => [...s.css.matchAll(/var\((--[\w-]+)/g)].filter((m) => !defined.has(m[1])).map((m) => `${s.name}: ${m[1]}`));

  assert.deepStrictEqual(unknown, []);
});
