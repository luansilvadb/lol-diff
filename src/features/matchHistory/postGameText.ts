// The post-game screen's figures as text.
import type { Params } from '../../shared/i18n/Translator.ts';
import type { PostObjectives } from './postGameModel.ts';

export const fmtInt = (v: number, locale: string) => Math.round(v).toLocaleString(locale);
// A lead: the plus and minus tell which side is ahead.
export const fmtLead = (v: number, locale: string) => `${v > 0 ? '+' : v < 0 ? '−' : ''}${fmtInt(Math.abs(v), locale)}`;
export const slashKda = (kda: { k: number; d: number; a: number }) => `${kda.k}/${kda.d}/${kda.a}`;

const COUNTED = ['kills', 'dragons', 'barons', 'towers'] as const;

// "16 kills, 3 dragons, Baron, 3 towers": what a team did not take is left out, except kills.
export function objectivesText(objectives: PostObjectives, t: (key: string, params?: Params) => string): string {
  return COUNTED.filter((key) => key === 'kills' || objectives[key] > 0)
    .map((key) => t(`postgame.${key}${objectives[key] === 1 ? '1' : ''}`, { n: objectives[key] }))
    .join(', ');
}
