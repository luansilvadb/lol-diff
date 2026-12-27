// What of the engine's answers goes on screen, as on an old radio: nothing until it is found, and
// then it stays. A step nobody worked out yet is taken out here, so that no screen can draw it, and
// a build on screen stays whole until the one for the new question goes as far: it changes once.
import type { Build, BuildItem, Kit, Progress, Worked } from '../../core/recommendation/generatedTypes.ts';

export interface Answer { kit: Kit | null; kitError?: string | null; items: Worked }

// `again`: the build is of the question before, and the one for this question is on the way.
export type Tuned<T> = T & { again?: boolean };

// The parts of a build there are to draw, each of them final.
export interface Found {
  // Runes, spells and skills: they are worked out together.
  runes: boolean;
  items: boolean;
  reasons: boolean;
  again: boolean;
  failed: boolean;
}

const STEPS: Progress[] = ['quick', 'runes', 'items', 'whole'];

export const reached = (items: Worked, step: Progress) => !items.failed && STEPS.indexOf(items.progress) >= STEPS.indexOf(step);

// `old`: the answer is still the one to the question before.
export function foundOf(answer: Tuned<{ items: Worked }> | null | undefined, error: unknown = null, old = false): Found {
  const failed = !!error || !!answer?.items.failed;
  const has = (step: Progress) => !failed && !!answer && reached(answer.items, step);
  return { runes: has('runes'), items: has('items'), reasons: has('whole'), again: !failed && (old || !!answer?.again), failed };
}

const NO_ITEMS = { starters: [], boots: null, core: [], later: [], situational: [], full: [], order: [], next: null };
const unexplained = (items: BuildItem[]) => items.map((item) => ({ ...item, reasons: [] }));

export function withoutReasons(build: Build): Build {
  const { boots, core, later, situational, next } = build;
  return {
    ...build, boots: boots && { ...boots, reasons: [] }, next: next && { ...next, reasons: [] },
    core: unexplained(core), later: unexplained(later), situational: unexplained(situational),
  };
}

// The answer with nothing in it that was not worked out for its question.
function workedOut<T extends Answer>(answer: T): T {
  const { kit, items } = answer;
  if (answer.kitError || items.failed) return { ...answer, kit: null, items: { ...items, progress: 'whole', failed: true } };
  if (!kit || !reached(items, 'runes')) return { ...answer, kit: null };
  if (reached(items, 'whole')) return answer;
  const build = reached(items, 'items') ? withoutReasons(kit.build) : { ...kit.build, ...NO_ITEMS };
  return { ...answer, kit: { ...kit, build } };
}

const seat = (kit: Kit) => `${kit.build.championId} ${kit.build.role}`;

// `last` is what is on screen; `most` is the last step the screen has something to show of.
export function tuned<T extends Answer>(next: T, last: Tuned<T> | null | undefined, most: Progress = 'whole'): Tuned<T> {
  const answer = workedOut(next);
  const step = ({ items }: Answer) => Math.min(STEPS.indexOf(items.progress), STEPS.indexOf(most));
  const holds = !answer.items.failed && !!next.kit && !!last?.kit && seat(last.kit) === seat(next.kit) && step(next) < step(last);
  return holds ? { ...answer, kit: last.kit, items: last.items, again: true } : { ...answer, again: false };
}
