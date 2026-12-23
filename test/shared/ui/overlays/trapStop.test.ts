import { describe, expect, it } from 'vitest';
import { trapStop } from '../../../../src/shared/ui/overlays/trapStop';

describe('trapStop', () => {
  it('goes round at either end and leaves the middle to the browser', () => {
    expect([trapStop(2, 3, false), trapStop(0, 3, true)]).toEqual([0, 2]);
    expect([trapStop(0, 3, false), trapStop(2, 3, true)]).toEqual([null, null]);
  });

  it('brings in a focus that is on none of the stops', () => {
    expect([trapStop(-1, 3, false), trapStop(-1, 3, true)]).toEqual([0, 2]);
  });
});
