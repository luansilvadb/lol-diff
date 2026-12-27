// The loading screen's short texts.
import type { Rank } from '../../core/lcu/types.ts';

export const lowerFirst = (text: string) => text.charAt(0).toLocaleLowerCase() + text.slice(1);

// "Emerald III", "Unranked", or nothing when the rank is unknown (bots, hidden players).
export function rankName(rank: Rank | null | undefined, t: (key: string) => string): string {
  if (!rank) return '';
  if (!rank.tier) return t('rank.unranked');
  return [t(`rank.${rank.tier}`), rank.division].filter(Boolean).join(' ');
}
