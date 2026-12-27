// What is said of where a champion stands. Each sentence says no more than its number does.
import type { ProgressReading, Role } from '../../core/data/types.ts';
import type { Translator } from '../../shared/i18n/Translator.ts';
import { fmtFixed, fmtSigned } from '../../shared/lib/format.ts';
import type { Move } from './moves.ts';
import type { Filter, Standing } from './standings.ts';
import { edgeOf, verdictOfEdge, waitOf, type Edge } from './verdict.ts';

type Text = Pick<Translator, 't' | 'locale'>;

export const verdictText = ({ verdict, unseen }: Standing, t: Text['t']) => t(unseen ? 'progress.new' : `progress.verdict.${verdict}`);

// The name of a portrait of the album: the lane only where the album is told apart by it.
export function cellText(one: Standing, t: Text['t'], withRole: boolean): string {
  const name = withRole && one.role ? `${one.name}, ${t(`role.${one.role}`)}` : one.name;
  return `${name}: ${verdictText(one, t)}`;
}

function measuringText(one: Standing, t: Text['t']): string {
  if (one.unseen) return t('progress.say.new');
  if (one.lane?.untried) return t('progress.say.untried');
  const wait = waitOf(one.lane);
  return wait ? t('progress.say.missing', { n: wait.missing }) : t('progress.say.waiting');
}

export function sentence(one: Standing, { t, locale }: Text): string {
  const edge = edgeOf(one.lane);
  if (one.verdict === 'measuring' || !edge) return measuringText(one, t);
  // Runes and items are judged together: one of them may hold back a number that is good on its own.
  if (one.verdict !== verdictOfEdge(edge)) return t('progress.say.part');
  return t(`progress.say.${one.verdict}`, { n: fmtFixed(Math.abs(edge.wins), locale, 1) });
}

// The large figure: the wins, how much of the measuring is done, or that there is none to give.
export function figure(one: Standing, { t, locale }: Text): { text: string; words: boolean } {
  const edge = edgeOf(one.lane);
  if (one.verdict !== 'measuring' && edge) return { text: fmtSigned(edge.wins, locale, 1), words: false };
  if (one.unseen) return { text: '0%', words: false };
  const wait = waitOf(one.lane);
  // Rounded down: 100% would be an answer.
  return wait ? { text: `${Math.floor(wait.share * 100)}%`, words: false } : { text: t('progress.still'), words: true };
}

export const spanText = ({ wins, margin }: Edge, { t, locale }: Text) =>
  t('progress.span', { low: fmtSigned(wins - margin, locale, 1), high: fmtSigned(wins + margin, locale, 1) });

export function moveText({ standing, before }: Move, t: Text['t']): string {
  if (standing.verdict === before) return t(`progress.same.${before}`);
  return t('progress.moved', { was: t(`progress.was.${before}`), now: t(`progress.now.${standing.verdict}`) });
}

export const filterText = (filter: Filter, t: Text['t']) =>
  (filter === 'all' || filter === 'pool' ? t(`progress.filter.${filter}`) : t(`role.${filter as Role}`));

// The day is written without a time, which a time zone would move to the day before.
export const dayText = (at: string, locale: string) => new Date(at).toLocaleDateString(locale, { timeZone: 'UTC' });

export const stampText = ({ at, patch }: ProgressReading, { t, locale }: Text) => t('progress.stamp', { day: dayText(at, locale), patch });
