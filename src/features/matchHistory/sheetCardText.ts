// Who the player is, as the sheet's card writes it: Riot ID, side with role, and rank.
import type { Role } from '../../core/data/types.ts';
import type { Rank } from '../../core/lcu/types.ts';
import type { Params } from '../../shared/i18n/Translator.ts';
import { tierName } from './historyText.ts';
import type { SheetAccount } from './sheetData.ts';

type Translate = (key: string, params?: Params) => string;

// The account's full Riot ID once it is known; until then, the name the match gave.
export function riotId(account: Pick<SheetAccount, 'name' | 'tag'> | null, matchName: string): string {
  if (!account?.name) return matchName;
  return `${account.name}${account.tag ? `#${account.tag}` : ''}`;
}

// Side and role in one line; without a side, the role alone.
export function sideText(position: Role | null, ally: boolean | null, t: Translate): string {
  const role = position ? t(`role.${position}`) : '';
  if (ally === null) return role;
  return [t(ally ? 'draft.allies' : 'player.enemy'), role.toLocaleLowerCase()].filter(Boolean).join(', ');
}

// The current rank, else where the last season ended, else unranked; null when nothing is known.
export function rankText(rank: Rank | null, t: Translate): string | null {
  if (rank?.tier) return [tierName(rank, t), t('rank.lp', { n: rank.lp ?? 0 })].join(', ');
  if (rank?.previous) return t('history.unrankedBefore', { rank: tierName(rank.previous, t) });
  return rank ? t('rank.unranked') : null;
}
