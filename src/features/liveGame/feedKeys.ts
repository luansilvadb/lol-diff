// A lasting name for each event of the feed, newest first, so that only the new ones come in.
// Two alike at the same instant (a pair of towers) are numbered from the oldest, whose name must
// not change when the other arrives.
import type { FeedEvent } from '../../core/live/types.ts';

export function feedKeys(feed: FeedEvent[]): string[] {
  const seen = new Map<string, number>();
  const keys = [...feed].reverse().map((e) => {
    const name = [e.t, e.type, e.team, e.killer, e.victim].join('-');
    const n = (seen.get(name) ?? 0) + 1;
    seen.set(name, n);
    return `${name}-${n}`;
  });
  return keys.reverse();
}
