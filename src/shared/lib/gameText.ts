// The game's own descriptions, in its HTML.

const BREAKS = /(?:\s*<br\s*\/?>\s*)+/i;
const CLOSED = /[.,:;!?]\s*$/;

// In one line. The game ends a sentence by breaking the line, not always with a full stop: without
// the break it needs one.
export function inOneLine(html: string): string {
  const lines = html.split(BREAKS).filter(Boolean);
  const closed = (line: string) => CLOSED.test(line.replace(/<[^>]*>/g, ''));
  return lines.map((line, i) => (i === lines.length - 1 || closed(line) ? line : `${line}.`)).join(' ');
}
