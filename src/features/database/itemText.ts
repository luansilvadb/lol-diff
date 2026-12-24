// Riot's item description (Data Dragon markup, sanitized by the database builder): which part of
// it is shown, and its split for the item panel into the lines of <stats> and the paragraphs after
// it with each passive's name on the same line as its text.
import type { UiItem } from './types.ts';

export interface ItemText { stats: string[]; paragraphs: string[] }

// Defects in Riot's own texts: a cooldown of "(0s)" (with what it was counted per), a duration of
// nothing ("por 0s", "for  seconds") and times left in milliseconds ("25000s"). The effect texts
// come from the game's files and carry some of the same.
const NO_COOLDOWN = /\s*\(0 ?s\)(?: por alvo| per target)?/g;
const NO_DURATION = / (?:por 0 ?s\b|for {2,}seconds)/g;
const MILLISECONDS = /\b(\d{4,})(s\b| seconds\b| segundos\b)/g;

export const cleanItemText = (html: string) => html
  .replace(NO_COOLDOWN, '')
  .replace(NO_DURATION, '')
  .replace(MILLISECONDS, (_all, ms: string, unit: string) => `${Number(ms) / 1000}${unit}`);

// The effects say what the description's passives and actives say, with the numbers: beside them
// only the stats of the description stay.
export function shownDescription({ description = '', effects }: Pick<UiItem, 'description' | 'effects'>): string {
  return effects?.length ? /<stats>[\s\S]*?<\/stats>/.exec(description)?.[0] ?? '' : description;
}

const BREAK = '<br\\s*/?>';
const trimBreaks = (html: string) => html.replace(new RegExp(`^(?:\\s|${BREAK})+|(?:\\s|${BREAK})+$`, 'g'), '');

// A name alone on its line, unless another name follows it (a heading over several actives).
const HEADING = new RegExp(`(^|${BREAK})<(passive|active)>([^<]*)</\\2>(\\s*\\([^)<]*\\))?${BREAK}(?!\\s*<(?:passive|active)>)`, 'g');

const inline = (paragraph: string) => paragraph.replace(HEADING, (_all, before: string, tag: string, name: string, extra = '') => {
  const stop = /[:.!?]$/.test(name) ? '' : '.';
  return `${before}<${tag}>${name}</${tag}>${extra}${stop} `;
});

// Riot writes decimals with a dot in every language; tags carry no digits.
const decimals = (html: string, lang: string) => (lang === 'pt-BR' ? html.replace(/(\d)\.(\d)/g, '$1,$2') : html);

export function itemText(html: string, lang: string): ItemText {
  const body = decimals(html.replace(/<\/?maintext>/g, ''), lang);
  const block = /<stats>([\s\S]*?)<\/stats>/.exec(body);
  const stats = block ? block[1].split(new RegExp(BREAK)).map((line) => line.trim()).filter(Boolean) : [];
  const rest = block ? body.replace(block[0], '') : body;
  const paragraphs = rest.split(new RegExp(`(?:${BREAK}\\s*){2,}`)).map(trimBreaks).filter(Boolean).map(inline);
  return { stats, paragraphs };
}
