// The figures and ranks of History and of the player sheet as text.
import type { Rank } from '../../core/lcu/types.ts';
import type { Params } from '../../shared/i18n/Translator.ts';
import { fmtFixed } from '../../shared/lib/format.ts';

type Translate = (key: string, params?: Params) => string;

export const oneDecimal = (v: number | null, locale: string) => (v === null ? '—' : fmtFixed(v, locale, 1));

export const whole = (share: number | null) => (share === null ? '—' : `${Math.round(share * 100)}%`);

// The match by its champions; only the player's without a lane opponent. {champ} and {enemy} are
// ids the translator writes as names.
export const matchName = (game: { championId: string; opponentId: string | null }, t: Translate, champName: (id: string) => string) =>
  (game.opponentId ? t('history.versus', { champ: game.championId, enemy: game.opponentId }) : champName(game.championId));

export const count = (n: number, one: string, many: string, t: Translate) => t(n === 1 ? one : many, { n });

export const recordText = (wins: number, losses: number, t: Translate) =>
  `${count(wins, 'history.winsOne', 'history.winsMany', t)}, ${count(losses, 'history.lossesOne', 'history.lossesMany', t)}`;

export const tierName = (rank: { tier: string | null; division?: string | null }, t: Translate) =>
  `${t(`rank.${rank.tier}`)}${rank.division && rank.division !== 'NA' ? ` ${rank.division}` : ''}`;

// The season's ranked record behind a rank; null without ranked games.
export function seasonText(rank: Rank | null | undefined, t: Translate): string | null {
  const games = rank?.tier ? rank.wins + rank.losses : 0;
  return rank && games ? t('rank.winrate', { pct: Math.round((rank.wins / games) * 100), games }) : null;
}

export interface Headline { text: string; detail: string | null }

// The one rank of the screen's head: Solo/Duo, else Flex, else where the last season ended.
export function headlineRank(ranks: { solo: Rank | null; flex: Rank | null } | null | undefined, t: Translate): Headline {
  const queue = (['solo', 'flex'] as const).find((q) => ranks?.[q]?.tier);
  const rank = queue ? ranks?.[queue] : null;
  if (queue && rank) {
    const detail = [t('rank.lp', { n: rank.lp ?? 0 }), seasonText(rank, t)].filter(Boolean).join(', ');
    return { text: t('history.rankIn', { rank: tierName(rank, t), queue: t(`queue.${queue}`) }), detail };
  }
  const previous = ranks?.solo?.previous ?? ranks?.flex?.previous;
  return { text: previous ? t('history.unrankedBefore', { rank: tierName(previous, t) }) : t('rank.unranked'), detail: null };
}

// A play-style trait's figures as the texts take them: numbers written for the locale.
export function traitParams(value: number | string | null, locale: string): Params {
  return { v: typeof value === 'number' ? value.toLocaleString(locale) : value, champ: value };
}
