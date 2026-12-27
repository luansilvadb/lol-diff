// The order the suggestions are listed in. Each pick of the draft moves some notes a little, and a
// list that shuffles for that is hard to read and says nothing new.
import type { CounterPick } from '../../core/recommendation/generatedTypes.ts';

// The whole number a note is shown as; halves go away from zero, as in `fmtSigned`.
const shown = ({ score }: CounterPick) => Math.sign(score) * Math.round(Math.abs(score));

// The champions on screen keep their places, but for one whose number is now higher than another's;
// the new ones go in by their notes. So nobody is ever listed under a lower number.
export function steadyOrder(now: CounterPick[], before: readonly CounterPick[] = []): CounterPick[] {
  const places = new Map(before.map((pick, i) => [pick.id, i]));
  const place = (pick: CounterPick) => places.get(pick.id) ?? Infinity;
  const stayed = now.filter((pick) => places.has(pick.id)).sort((a, b) => place(a) - place(b));
  const listed: CounterPick[] = [];
  const insert = (pick: CounterPick, note: (pick: CounterPick) => number) => {
    const at = listed.findIndex((other) => note(pick) > note(other));
    listed.splice(at < 0 ? listed.length : at, 0, pick);
  };
  for (const pick of stayed) insert(pick, shown);
  for (const pick of now) if (!places.has(pick.id)) insert(pick, (one) => one.score);
  return listed;
}
