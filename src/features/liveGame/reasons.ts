// Why an item is worth buying, in words: the engine's reasons, or else what the item gives, when
// nothing about this match stands out for it.
import type { ItemOption } from '../../core/recommendation/generatedTypes.ts';
import type { TextKey } from '../../core/shared/json.ts';

type Translate = (key: string, params?: TextKey['params']) => string;

export function reasonTexts(t: Translate, { reasons, stats }: Pick<ItemOption, 'reasons' | 'stats'>): string[] {
  if (reasons.length) return reasons.map((r) => t(r.key, r.params));
  return stats.length ? [stats.map((s) => t(`stat.${s}`)).join(', ')] : [];
}
