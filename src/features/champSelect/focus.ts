// The champion the screen is about and how its reasons are shown.
import type { CounterPick, Reason } from '../../core/recommendation/generatedTypes.ts';

const HEADLINE = 4;
// Wins in 100 a weak point must take to have a place on a counter's card.
const WEAK = -0.5;
// From this many letters in one word, a name needs smaller display type to fit.
const LONG_WORD = 11;

// The player's own champion (picked or intended), else the counter they clicked while it is
// still a candidate, else the first recommendation.
export function focusOf(mine: string | null, preview: string | null, candidates: CounterPick[]): string | null {
  return mine ?? candidates.find((c) => c.id === preview)?.id ?? candidates[0]?.id ?? null;
}

// At most four reasons, strongest first; a weak point left out takes the fourth place.
export function headlineReasons(reasons: Reason[]): Reason[] {
  const first = reasons.slice(0, HEADLINE);
  const worst = reasons[reasons.length - 1];
  return reasons.length > HEADLINE && (worst.delta ?? 0) < 0 ? [...first.slice(0, HEADLINE - 1), worst] : first;
}

// The two points of a counter's card: the best one and the worst weak point, or what is not known of
// it, or the next best.
export function cardReasons(reasons: Reason[]): Reason[] {
  const good = reasons.filter((r) => (r.delta ?? 0) > 0);
  const weak = reasons.findLast((r) => (r.delta ?? 0) <= WEAK);
  const unknown = reasons.find((r) => !r.delta);
  return [good[0], weak ?? unknown ?? good[1]].filter((r): r is Reason => !!r);
}

// The translation key of a reason's few-word form.
export function shortKey(reason: Reason): string {
  if (reason.key === 'counter.history') return `draft.short.${(reason.delta ?? 0) > 0 ? 'historyGood' : 'historyBad'}`;
  return reason.key.replace(/^reason\./, 'draft.short.');
}

// What the number of a score counts. The number alone says which way it goes, with its sign; one win
// is what is shown as one, whatever is behind the rounding.
export function scoreKey(score: number, opponent: string | null): string {
  const one = Math.round(Math.abs(score)) === 1;
  return `draft.score${opponent ? 'Vs' : 'Blind'}${one ? 'One' : ''}`;
}

export const hasLongName = (name: string) => name.split(' ').some((word) => word.length >= LONG_WORD);
