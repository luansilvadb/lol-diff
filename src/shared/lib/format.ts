// Number and time formats shared by the views. Numbers take the locale of the app's language, for
// its decimal and thousands separators.

export const fmtMinutes = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
// Always `digits` decimals.
export const fmtFixed = (v: number, locale: string, digits: number) =>
  v.toLocaleString(locale, { minimumFractionDigits: digits, maximumFractionDigits: digits });
// A lead or a loss, always with its sign; what rounds to zero has none.
export const fmtSigned = (v: number, locale: string, digits = 0) =>
  v.toLocaleString(locale, { minimumFractionDigits: digits, maximumFractionDigits: digits, signDisplay: 'exceptZero' }).replace('-', '−');
export const rateFromOffset = (value: number) => Math.min(99, Math.max(1, 50 + Math.sign(value) * Math.round(Math.abs(value))));
export const fmtRate = (rate: number, locale: string) => `${Math.round(rate).toLocaleString(locale)}%`;
export const fmtWinRate = (offset: number | null | undefined, locale: string) => offset == null ? '—' : fmtRate(rateFromOffset(offset), locale);
export const fmtGold = (v: number, locale: string) =>
  (Math.abs(v) >= 1000 ? `${(v / 1000).toLocaleString(locale, { maximumFractionDigits: 1 })}k` : String(Math.round(v)));
export const kdaRatio = (k: number, d: number, a: number, locale: string) => fmtFixed((k + a) / Math.max(1, d), locale, 2);
export const pct = (x: number | null | undefined) => (x === null || x === undefined ? '—' : `${Math.round(x * 100)}%`);
export const percent = (wins: number, games: number) => (games ? Math.round((wins / games) * 100) : 0);
// Riot numbers its files 16.24.1 and tells the player 26.24, from season 15 on. Only for what is
// shown: folders, links and comparisons keep the number of the files.
export const fmtPatch = (version: string) => {
  const parts = /^(\d+)\.(\d+)(\.\d+)*$/.exec(version);
  if (!parts) return version;
  const season = Number(parts[1]);
  return `${season >= 15 ? season + 10 : season}.${parts[2]}`;
};
export const fmtDate = (ms: number, locale: string) => new Date(ms).toLocaleString(locale, { dateStyle: 'short', timeStyle: 'short' });

// The class of a lead, which gives it the colour of the side that has it.
export const leadTone = (v: number) => (v > 0 ? 'ahead' : v < 0 ? 'behind' : '');

// Joins class names, skipping empty ones.
export const cx = (...names: (string | false | null | undefined)[]) => names.filter(Boolean).join(' ');
