// When a match happened, in words: "today, 21:40" in the list and "7 h ago" on the player sheet.
import type { Params } from '../../shared/i18n/Translator.ts';

type Translate = (key: string, params?: Params) => string;

const HOUR = 3_600_000;
const startOfDay = (ms: number) => new Date(ms).setHours(0, 0, 0, 0);
// Calendar days, so a match before midnight is "yesterday" minutes later (rounded: a day with a
// clock change is not 24 h long).
export const daysBetween = (from: number, to: number) => Math.round((startOfDay(to) - startOfDay(from)) / (24 * HOUR));

// "21 dez": Intl writes "21 de dez." in Portuguese, too long for the list.
export function dayMonth(ms: number, locale: string, now: number): string {
  const date = new Date(ms);
  const parts = new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short' }).formatToParts(date);
  const part = (type: string) => parts.find((p) => p.type === type)?.value.replace('.', '') ?? '';
  const year = date.getFullYear() === new Date(now).getFullYear() ? '' : ` ${date.getFullYear()}`;
  return `${part('day')} ${part('month')}${year}`;
}

export const clockTime = (ms: number, locale: string) => new Date(ms).toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' });

export function whenLabel(created: number, now: number, locale: string, t: Translate): string {
  const days = daysBetween(created, now);
  const day = days === 0 ? t('history.today') : days === 1 ? t('history.yesterday') : dayMonth(created, locale, now);
  return `${day}, ${clockTime(created, locale)}`;
}

export function agoLabel(created: number, now: number, t: Translate): string {
  const hours = Math.floor(Math.max(0, now - created) / HOUR);
  if (!hours) return t('player.agoMinutes', { n: Math.max(1, Math.floor(Math.max(0, now - created) / 60_000)) });
  if (hours < 24) return t('player.agoHours', { n: hours });
  const days = Math.floor(hours / 24);
  return t(days === 1 ? 'player.agoDay' : 'player.agoDays', { n: days });
}
