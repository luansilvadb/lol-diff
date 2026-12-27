// The champion the screen is about and how its reasons are shown.
import type { CounterPick, Reason } from '../../core/recommendation/generatedTypes.ts';
import type { Translator } from '../../shared/i18n/Translator.ts';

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

// Only the want of matches weighs nothing. It is why a champion has no number, so neither cut
// below may leave it out.
const unmeasured = (reasons: Reason[]) => reasons.find((r) => !r.delta);

// At most four reasons, strongest first; a weak point left out takes a place among them.
export function headlineReasons(reasons: Reason[]): Reason[] {
  if (reasons.length <= HEADLINE) return reasons;
  const worst = reasons[reasons.length - 1];
  const kept = [unmeasured(reasons), (worst.delta ?? 0) < 0 ? worst : undefined].filter((r): r is Reason => !!r);
  const others = reasons.filter((r) => !kept.includes(r)).slice(0, HEADLINE - kept.length);
  return reasons.filter((r) => kept.includes(r) || others.includes(r));
}

// The two points of a counter's card: the best one and the worst weak point, or the next best.
// Without a measurement the second place says so.
export function cardReasons(reasons: Reason[]): Reason[] {
  const good = reasons.filter((r) => (r.delta ?? 0) > 0);
  const weak = reasons.findLast((r) => (r.delta ?? 0) <= WEAK);
  const unknown = unmeasured(reasons);
  const points = unknown ? [good[0] ?? weak, unknown] : [good[0], weak ?? good[1]];
  return points.filter((r): r is Reason => !!r);
}

// The translation key of a reason's few-word form.
export function shortKey(reason: Reason): string {
  if (reason.key === 'counter.history') return `draft.short.${(reason.delta ?? 0) > 0 ? 'historyGood' : 'historyBad'}`;
  return reason.key.replace(/^reason\./, 'draft.short.');
}

// The line of a counter's card. A weak point says "but" only after a point to set it against.
export function cardLine(reasons: Reason[], t: Translator['t']): string {
  const line = cardReasons(reasons).map((r, i) => {
    const point = t(shortKey(r), r.params);
    return i && (r.delta ?? 0) < 0 ? t('draft.but', { point }) : point;
  }).join(', ');
  return line.charAt(0).toUpperCase() + line.slice(1);
}

export function reasonDirection(delta: number | undefined): { symbol: '↑' | '↓'; key: 'draft.helps' | 'draft.hurts' } | null {
  if (!delta) return null;
  return delta > 0 ? { symbol: '↑', key: 'draft.helps' } : { symbol: '↓', key: 'draft.hurts' };
}

export const hasLongName = (name: string) => name.split(' ').some((word) => word.length >= LONG_WORD);
