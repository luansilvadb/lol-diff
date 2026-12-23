import { describe, expect, it } from 'vitest';
import { sliderFill } from '../../../src/features/settings/slider';

const stop = (fill: string) => /transparent (calc\([^)]*\))/.exec(fill)?.[1];

describe('sliderFill', () => {
  it('ends at the centre of the thumb', () => {
    expect(stop(sliderFill(40, 40, 100))).toBe('calc(0% + 10px)');
    expect(stop(sliderFill(100, 40, 100))).toBe('calc(100% + -10px)');
    expect(stop(sliderFill(100, 60, 140))).toBe('calc(50% + 0px)');
  });

  it('stays inside the track for a value saved out of range', () => {
    expect(sliderFill(20, 40, 100)).toBe(sliderFill(40, 40, 100));
    expect(sliderFill(900, 40, 100)).toBe(sliderFill(100, 40, 100));
  });
});
