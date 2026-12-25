// The card shows the option picked among the others; the suggestion takes its place beside it.
import type { Advice, ItemOption } from '../../core/recommendation/generatedTypes.ts';

export function focusOn(advice: Advice, id: number | null): { focus: ItemOption | null; others: ItemOption[]; suggested: boolean } {
  const all = advice.main ? [advice.main, ...advice.others] : advice.others;
  const picked = id === null ? undefined : all.find((o) => o.id === id);
  if (!picked || picked === advice.main) return { focus: advice.main, others: advice.others, suggested: true };
  return { focus: picked, others: all.filter((o) => o !== picked).slice(0, 2), suggested: false };
}
