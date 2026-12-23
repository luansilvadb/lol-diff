import { describe, expect, it } from 'vitest';
import type { FeedEvent } from '../../../src/core/live/types';
import { feedKeys } from '../../../src/features/liveGame/feedKeys';

const event = (t: number, patch: Partial<FeedEvent> = {}): FeedEvent => ({ t, type: 'kills', team: 'ally', killer: 'Ahri', victim: 'Zed', dragon: null, stolen: false, ...patch });

describe('feedKeys', () => {
  it('names every event apart', () => {
    const keys = feedKeys([event(90), event(60, { killer: 'Jinx' }), event(60)]);
    expect(new Set(keys).size).toBe(3);
  });

  it('keeps the names of the old ones when a new one arrives', () => {
    const old = [event(60), event(30)];
    expect(feedKeys([event(90), ...old]).slice(1)).toEqual(feedKeys(old));
  });

  it('tells two alike at the same instant apart, the older keeping its name', () => {
    const tower = event(60, { type: 'towers', killer: null, victim: null });
    const [first] = feedKeys([tower]);
    const [newer, older] = feedKeys([tower, tower]);
    expect(older).toBe(first);
    expect(newer).not.toBe(first);
  });

  it('takes an empty feed', () => {
    expect(feedKeys([])).toEqual([]);
  });
});
