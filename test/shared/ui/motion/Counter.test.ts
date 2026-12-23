import { readdirSync, readFileSync } from 'node:fs';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { Counter } from '../../../../src/shared/ui/motion/Counter';

const styles = new URL('../../../../src/styles/', import.meta.url);

describe('Counter', () => {
  it('shows the figure as it is formatted', () => {
    expect(renderToStaticMarkup(createElement(Counter, { value: 84.4, format: (v: number) => `${Math.round(v)}%` }))).toBe('<data value="84.4">84%</data>');
  });

  // The sheets style bare spans as captions: a figure in one came out small and grey.
  it('is an element no sheet styles, so it looks like what it is put in', () => {
    const selectors = readdirSync(styles).filter((f) => f.endsWith('.css'))
      .flatMap((f) => readFileSync(new URL(f, styles), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '').match(/[^{}]+(?=\{)/g) ?? []);
    expect(selectors.length).toBeGreaterThan(100);
    expect(selectors.filter((s) => /(^|[\s,>+~])data(?![\w-])/.test(s))).toEqual([]);
  });
});
