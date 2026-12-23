import { describe, expect, it } from 'vitest';
import { wholeHeight } from '../../../src/features/liveGame/wholeBlocks';

describe('wholeHeight', () => {
  it('cuts after the last block that fits whole', () => {
    expect(wholeHeight([22, 92, 180, 222, 264, 320], 250)).toBe(222);
    expect(wholeHeight([22, 92, 180, 222], 222)).toBe(222);
  });

  it('takes a block that ends within half a pixel of the limit', () => {
    expect(wholeHeight([100, 200.4], 200)).toBe(200.4);
    expect(wholeHeight([100, 201], 200)).toBe(100);
  });

  it('does not depend on the order of the blocks', () => {
    // A list is measured after the items inside it.
    expect(wholeHeight([50, 300, 90, 120, 160], 130)).toBe(120);
  });

  it('keeps all the room when not even one block fits', () => {
    expect(wholeHeight([400, 500], 300)).toBe(300);
    expect(wholeHeight([], 300)).toBe(300);
  });
});
