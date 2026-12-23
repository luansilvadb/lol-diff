// Number and time formats shared by the views. Numbers take the locale of the app's language, for
// its decimal and thousands separators.

export const fmtMinutes = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
// Always `digits` decimals.
export const fmtFixed = (v: number, locale: string, digits: number) =>
  v.toLocaleString(locale, { minimumFractionDigits: digits, maximumFractionDigits: digits });
export const fmtGold = (v: number, locale: string) =>
  (Math.abs(v) >= 1000 ? `${(v / 1000).toLocaleString(locale, { maximumFractionDigits: 1 })}k` : String(Math.round(v)));
export const kdaRatio = (k: number, d: number, a: number, locale: string) => fmtFixed((k + a) / Math.max(1, d), locale, 2);
export const pct = (x: number | null | undefined) => (x === null || x === undefined ? '—' : `${Math.round(x * 100)}%`);
export const percent = (wins: number, games: number) => (games ? Math.round((wins / games) * 100) : 0);
export const fmtDate = (ms: number, locale: string) => new Date(ms).toLocaleString(locale, { dateStyle: 'short', timeStyle: 'short' });

// The class of a lead, which gives it the colour of the side that has it.
export const leadTone = (v: number) => (v > 0 ? 'ahead' : v < 0 ? 'behind' : '');

// Joins class names, skipping empty ones.
export const cx = (...names: (string | false | null | undefined)[]) => names.filter(Boolean).join(' ');
