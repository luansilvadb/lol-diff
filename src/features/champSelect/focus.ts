// The champion the screen is about and how its reasons are shown.
import type { CounterPick, Reason } from '../../core/recommendation/generatedTypes.ts';

const HEADLINE = 4;
// A weak point worth a place on a counter's card.
const WEAK = -4;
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

// The two points of a counter's card: the best one and the worst weak point, or the next best.
export function cardReasons(reasons: Reason[]): Reason[] {
  const good = reasons.filter((r) => (r.delta ?? 0) > 0);
  const weak = reasons.findLast((r) => (r.delta ?? 0) <= WEAK);
  return [good[0], weak ?? good[1]].filter((r): r is Reason => !!r);
}

// The translation key of a reason's few-word form.
export function shortKey(reason: Reason): string {
  if (reason.key === 'counter.history') return `draft.short.${(reason.delta ?? 0) > 0 ? 'historyGood' : 'historyBad'}`;
  return reason.key.replace(/^reason\./, 'draft.short.');
}

export const hasLongName = (name: string) => name.split(' ').some((word) => word.length >= LONG_WORD);
