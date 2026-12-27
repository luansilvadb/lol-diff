import { readFileSync } from 'node:fs';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { test } from 'vitest';
import assert from 'node:assert';
import { Ghost } from '../../../src/features/builds/components/Ghost.tsx';

test('the shapes of what is being looked for have a class no button has, or the button would pulse', () => {
  const [, own] = /^<span class="([\w-]+) line"/.exec(renderToStaticMarkup(createElement(Ghost, { shape: 'line' }))) ?? [];
  const styles = (name: string) => readFileSync(new URL(`../../../src/styles/${name}.css`, import.meta.url), 'utf8');

  assert.match(styles('tuning'), new RegExp(`\\.${own}::before \\{`));
  assert.doesNotMatch(styles('controls'), new RegExp(`\\.${own}\\b`));
});
