// A rank in two short lines (tier, then league points or last season's rank) and the season
// record for a tooltip.
import type { Rank } from '../../core/lcu/types.ts';
import type { TextKey } from '../../core/shared/json.ts';
import { rankName } from './loadingText.ts';

type Translate = (key: string, params?: TextKey['params']) => string;

export function rankText(t: Translate, rank: Rank | null | undefined): { tier: string; detail: string; title: string } {
  if (!rank) return { tier: '', detail: '', title: '' };
  const tier = rankName(rank, t);
  if (!rank.tier) {
    const previous = rank.previous;
    return {
      tier,
      detail: previous ? t('live.rankBefore', { rank: [t(`rank.${previous.tier}`), previous.division].filter(Boolean).join(' ') }) : '',
      title: previous ? t('rank.previousHint') : '',
    };
  }
  const games = rank.wins + rank.losses;
  const title = games ? `${t('rank.record', { wins: rank.wins, losses: rank.losses })} · ${t('rank.winrate', { pct: Math.round((rank.wins / games) * 100), games })}` : '';
  return { tier, detail: t('rank.lp', { n: rank.lp ?? 0 }), title };
}
