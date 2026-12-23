// The loading screen's short texts, cut from the engine's longer ones: a champion in a line,
// a tip as a title and what to do, and dashes turned into sentences.
import { ALLY_RULES, type AllyTip } from '../../core/engine/team/allyTips.ts';
import type { Brief } from '../../core/engine/team/briefs.ts';
import type { Rank } from '../../core/lcu/types.ts';
import type { TextKey } from '../../core/shared/json.ts';

const DASH = ' — ';
// Where a headline ends: a colon, a dash or the end of a sentence. The dot of "Dr. Mundo" ends
// nothing.
const HEADLINE_END = /: | — |(?<!\b(?:Dr|Mr|Jr|Sr|St))[.!?…] +/;
// A longer card line takes a third row in the lane columns.
const BRIEF_LENGTH = 50;

const capital = (text: string) => text.charAt(0).toLocaleUpperCase() + text.slice(1);
const sentence = (text: string) => (/[.!?…]$/.test(text) ? text : `${text}.`);
export const lowerFirst = (text: string) => text.charAt(0).toLocaleLowerCase() + text.slice(1);

// "Play around X — reach them first." -> "Play around X. Reach them first."
export const sentences = (text: string) => text.split(DASH).map((part) => sentence(capital(part))).join(' ');

// The headline and what follows it; null when the text is all one clause.
function headline(text: string): [string, string | null] {
  const end = HEADLINE_END.exec(text);
  return end ? [text.slice(0, end.index), text.slice(end.index + end[0].length)] : [text, null];
}

// "X ganks well: keep the wave near." -> title "X ganks well" and the rest as the body; a tip in
// one clause keeps the given title.
export function splitTip(text: string, fallback: string): { title: string; body: string } {
  const [head, rest] = headline(text);
  return rest ? { title: head, body: sentences(rest) } : { title: fallback, body: sentences(text) };
}

// A keystone's warning without its second thought, which the details keep.
export const gist = (text: string) => sentences(text.split(';')[0]);

// The class and, in a short line, its most telling trait (two when both fit) or else what the
// class does. A curated brief keeps its first clause. `t` gets brief keys and loading.class.*.
export function shortBrief(brief: Brief | null | undefined, t: (key: string) => string): string {
  if (!brief) return '';
  const [name] = headline(t(brief.key));
  if (brief.key.startsWith('brief.champ.')) return sentence(name);
  const [first, second] = brief.traits.map((key) => t(key).replace(/\s*\([^)]*\)/g, ''));
  const line = (about: string) => `${sentence(name)} ${sentence(capital(about))}`;
  if (!first) return line(t(brief.key.replace('brief.class.', 'loading.class.')));
  // A trait with a comma of its own would read as two in a comma list.
  const both = second ? line(`${first}${first.includes(',') || second.includes(',') ? ';' : ','} ${second}`) : '';
  return both && both.length <= BRIEF_LENGTH ? both : line(first);
}

const priority = (key: string) => {
  const i = ALLY_RULES.findIndex(([rule]) => rule === key);
  return i < 0 ? ALLY_RULES.length : i;
};

// The tip to show first: the one whose rule ranks highest among all allies.
export function headlineTip(allies: AllyTip[]): TextKey | null {
  const tips = allies.flatMap((a) => a.tips);
  return tips.reduce<TextKey | null>((best, tip) => (!best || priority(tip.key) < priority(best.key) ? tip : best), null);
}

// "Emerald III", "Unranked", or nothing when the rank is unknown (bots, hidden players).
export function rankName(rank: Rank | null | undefined, t: (key: string) => string): string {
  if (!rank) return '';
  if (!rank.tier) return t('rank.unranked');
  return [t(`rank.${rank.tier}`), rank.division].filter(Boolean).join(' ');
}
