// Riot's item description (Data Dragon markup, sanitized by the database builder) split for the
// item panel: the lines of <stats>, then the paragraphs after it with each passive's name on the
// same line as its text.

export interface ItemText { stats: string[]; paragraphs: string[] }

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
