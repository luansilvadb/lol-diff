// Why an item is worth buying, in words: the engine's reasons, or else what the item gives, when
// nothing about this match stands out for it.
import type { ItemOption } from '../../core/recommendation/generatedTypes.ts';
import type { TextKey } from '../../core/shared/json.ts';

type Translate = (key: string, params?: TextKey['params']) => string;

// The engine's two-part reasons do not fit the single line of an option: these say them shorter.
const SHORT: Record<string, string> = Object.fromEntries(
  ['armor', 'mr', 'grievous', 'penVsArmor', 'penVsMr', 'vsHealth', 'cleanse'].map((k) => [`build.${k}`, `live.short.${k}`]));

export function shortReason(t: Translate, option: Pick<ItemOption, 'reasons' | 'stats'>): string {
  const first = option.reasons[0];
  return first && SHORT[first.key] ? t(SHORT[first.key]) : reasonTexts(t, option)[0] ?? '';
}

export function reasonTexts(t: Translate, { reasons, stats }: Pick<ItemOption, 'reasons' | 'stats'>): string[] {
  // The engine's longer reasons join two thoughts with a dash: a colon reads better here.
  if (reasons.length) return reasons.map((r) => t(r.key, r.params).replace(' — ', ': '));
  return stats.length ? [stats.map((s) => t(`stat.${s}`)).join(', ')] : [];
}
