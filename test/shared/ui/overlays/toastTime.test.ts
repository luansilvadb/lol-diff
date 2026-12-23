import { describe, expect, it } from 'vitest';
import { toastTime } from '../../../../src/shared/ui/overlays/toastTime';

describe('toastTime', () => {
  it('gives a short notice the least time and a longer one more', () => {
    expect(toastTime('Salvo', 'success')).toBe(3500);
    expect(toastTime('x'.repeat(60), 'success')).toBe(5700);
  });

  it('keeps errors longer, within limits', () => {
    expect(toastTime('x', 'error')).toBe(6000);
    expect(toastTime('x'.repeat(500), 'error')).toBe(12000);
    expect(toastTime('x'.repeat(500), 'info')).toBe(8000);
  });
});
