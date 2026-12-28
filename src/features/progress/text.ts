// What is said of where a champion stands. Each sentence says no more than its number does.
import type { ProgressReading, Role } from '../../core/data/types.ts';
import type { Translator } from '../../shared/i18n/Translator.ts';
import { fmtPatch } from '../../shared/lib/format.ts';
import { TIE } from './confidence.ts';
import type { Move } from './moves.ts';
import type { Filter, Standing } from './standings.ts';
import { waitOf } from './verdict.ts';

type Text = Pick<Translator, 't' | 'locale'>;

// A tie is said in its word: beside a number, it would read as one of the two being ahead.
export const scoreText = (confidence: number, t: Text['t'], key = 'progress.percent') =>
  (confidence === TIE ? t('progress.tie') : t(key, { n: confidence }));

export function cellText(one: Standing, t: Text['t'], withRole: boolean): string {
  const name = withRole && one.role ? `${one.name}, ${t(`role.${one.role}`)}` : one.name;
  const number = one.confidence === null ? t('progress.still') : scoreText(one.confidence, t, 'progress.confidence');
  return `${name}: ${number}`;
}

function measuringText(one: Standing, t: Text['t']): string {
  if (one.unseen) return t('progress.say.new');
  if (one.lane?.untried) return t('progress.say.untried');
  const wait = waitOf(one.lane);
  return wait ? t('progress.say.missing', { n: wait.missing }) : t('progress.say.waiting');
}

export function sentence(one: Standing, { t }: Text): string {
  return one.confidence === null ? measuringText(one, t) : '';
}

export const figure = (one: Standing, { t }: Text): { text: string; words: boolean } => one.confidence === null
  ? { text: t('progress.still'), words: true }
  : { text: scoreText(one.confidence, t, 'progress.confidence'), words: false };

export function moveText({ from, to }: Move, t: Text['t']): string {
  if (to === null) return t(from === null ? 'progress.still' : 'progress.move.again');
  // A tie is a word, which takes a phrase of its own after "now" where a number does not.
  if (from === null) return to === TIE ? t('progress.move.nowTie') : t('progress.move.now', { n: scoreText(to, t) });
  return t('progress.moved', { was: scoreText(from, t), now: scoreText(to, t) });
}

export const filterText = (filter: Filter, t: Text['t']) =>
  (filter === 'all' || filter === 'pool' ? t(`progress.filter.${filter}`) : t(`role.${filter as Role}`));

// The day is written without a time, which a time zone would move to the day before.
export const dayText = (at: string, locale: string) => new Date(at).toLocaleDateString(locale, { timeZone: 'UTC' });

export const stampText = ({ at, patch }: ProgressReading, { t, locale }: Text) => t('progress.stamp', { day: dayText(at, locale), patch: fmtPatch(patch) });
