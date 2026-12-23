import { describe, expect, it } from 'vitest';
import { atRest, cascadeDelay, onScreen } from '../../../src/shared/lib/cascade';

describe('cascadeDelay', () => {
  it('starts the first piece at once and the others in order', () => {
    expect(cascadeDelay(0, 4)).toBe(0);
    expect(cascadeDelay(2, 4)).toBeGreaterThan(cascadeDelay(1, 4));
  });

  it('starts the last of many pieces no later than the last of a few', () => {
    expect(cascadeDelay(99, 100)).toBeCloseTo(0.24);
    expect(cascadeDelay(199, 200)).toBeCloseTo(0.24);
  });

  it('does not stretch a few pieces over the whole time', () => {
    expect(cascadeDelay(1, 2)).toBeCloseTo(0.045);
  });

  it('brings in what changes in place almost together', () => {
    expect(cascadeDelay(1, 7, 'swap')).toBeGreaterThan(0);
    expect(cascadeDelay(6, 7, 'swap')).toBeCloseTo(0.09);
  });

  it('takes a single piece', () => {
    expect(cascadeDelay(0, 1)).toBe(0);
  });
});

describe('onScreen', () => {
  const rows = Array.from({ length: 100 }, (_, i) => ({ top: i * 60 - 120, bottom: i * 60 - 60 }));
  const self = (r: { top: number; bottom: number }) => r;

  it('leaves out what is above and below the window', () => {
    const seen = onScreen(rows, self, 600);
    expect(seen[0]).toBe(rows[2]);
    expect(seen.at(-1)).toBe(rows[11]);
  });

  it('keeps a short piece placed after a taller one of the same row', () => {
    const pieces = [{ top: 0, bottom: 900 }, { top: 700, bottom: 800 }, { top: 0, bottom: 300 }];
    expect(onScreen(pieces, self, 600)).toEqual([pieces[0], pieces[2]]);
  });

  it('stops reading a long list once it is far below', () => {
    let read = 0;
    onScreen(rows, (r) => { read += 1; return r; }, 600);
    expect(read).toBeLessThan(30);
  });

  it('takes nothing from an empty list', () => {
    expect(onScreen([], self, 600)).toEqual([]);
  });
});

describe('atRest', () => {
  it('ends a shift where the piece belongs', () => {
    expect(atRest('translateX(-22px)')).toBe('translateX(0px)');
    expect(atRest('translateY(12px)')).toBe('translateY(0px)');
  });

  it('ends a growth at the full size, not at nothing', () => {
    expect(atRest('scale(0.7)')).toBe('scale(1)');
    expect(atRest('scaleY(0)')).toBe('scaleY(1)');
  });
});
