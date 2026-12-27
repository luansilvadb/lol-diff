// Numbers and names as the in-game screen writes them: whole gold with the locale's separators.
import type { Scores } from '../../core/live/types.ts';
import type { BuyStep } from '../../core/recommendation/generatedTypes.ts';
import type { TextKey } from '../../core/shared/json.ts';
import { inOneLine } from '../../shared/lib/gameText.ts';

export const fmtNum = (locale: string, v: number) => Math.round(v).toLocaleString(locale);

// A lead or a gap: the sign tells which side it favours without relying on colour.
export function fmtSigned(locale: string, v: number): string {
  const n = Math.round(v);
  if (n > 0) return `+${fmtNum(locale, n)}`;
  return n < 0 ? `−${fmtNum(locale, -n)}` : '0';
}

export const fmtDec = (locale: string, v: number) => v.toLocaleString(locale, { minimumFractionDigits: 1, maximumFractionDigits: 1 });

export const shortKda = (s: Pick<Scores, 'kills' | 'deaths' | 'assists'>) => `${s.kills}/${s.deaths}/${s.assists}`;

export const fmtRatio = (locale: string, s: Pick<Scores, 'kills' | 'deaths' | 'assists'>) =>
  ((s.kills + s.assists) / Math.max(1, s.deaths)).toLocaleString(locale, { minimumFractionDigits: 2, maximumFractionDigits: 2 });

export const csPerMinute = (cs: number, seconds: number) => cs / Math.max(1, seconds / 60);

// Where an item of the buy order stands. No gold buys boots the game does not sell yet.
export function stepStanding(t: (key: string, params?: TextKey['params']) => string, locale: string, { state, missing }: Pick<BuyStep, 'state' | 'missing'>): string {
  if (state === 'owned') return t('live.bought');
  if (state === 'waiting') return t('live.afterFree');
  return missing > 0 ? t('live.missingN', { n: fmtNum(locale, missing) }) : t('live.affordShort');
}

// "Name#TAG" without the tag, which tells players nothing during a match.
export const gameName = (riotId: string) => riotId.split('#')[0];

// The game's short descriptions as one plain line: what comes before the first blank line.
export const firstParagraph = (html: string) => plainText(html.split(/<br\s*\/?>\s*<br\s*\/?>/i)[0]);

export const plainText = (html: string) => inOneLine(html).replace(/<[^>]*>/g, '').replace(/\s+/g, ' ').trim();
