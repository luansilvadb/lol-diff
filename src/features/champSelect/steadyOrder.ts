// The order the suggestions are listed in. Each pick of the draft moves every note a little, and a
// list that shuffles for that is hard to read and says nothing new.
import type { CounterPick } from '../../core/recommendation/generatedTypes.ts';

// Points a champion must have over one listed above it to pass it.
const PASSES = 3;

// The champions on screen keep their places, but for one that has clearly passed another; the new
// ones go in by their points.
export function steadyOrder(now: CounterPick[], before: readonly CounterPick[] = []): CounterPick[] {
  const places = new Map(before.map((pick, i) => [pick.id, i]));
  const place = (pick: CounterPick) => places.get(pick.id) ?? Infinity;
  const stayed = now.filter((pick) => places.has(pick.id)).sort((a, b) => place(a) - place(b));
  const listed: CounterPick[] = [];
  const insert = (pick: CounterPick, over: number) => {
    const at = listed.findIndex((other) => pick.score - other.score >= over);
    listed.splice(at < 0 ? listed.length : at, 0, pick);
  };
  for (const pick of stayed) insert(pick, PASSES);
  for (const pick of now) if (!places.has(pick.id)) insert(pick, 1);
  return listed;
}
