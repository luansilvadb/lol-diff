// What a screen asks the engine, and working it out ahead of the screen that shows it.
import type { EngineService } from './EngineService.ts';

export interface Question<T> {
  // All the answer depends on.
  key: string;
  // `publish` shows part of an answer while the rest is on the way; `last` is what is on screen.
  ask: (publish: (partial: T) => void, last: T | undefined) => Promise<T>;
  // Other keys the same answer serves.
  alsoFor?: (answer: T) => string[];
}

// A window is not held back longer than this: a slow client then shows it loading.
const LONGEST = 300;

export function prepare<T>(engine: EngineService, { key, ask }: Question<T>): Promise<void> {
  if (engine.views.peek(key) !== undefined) return Promise.resolve();
  // A failure is the screen's to show, when it asks for itself.
  const answered = ask(() => {}, undefined).then((answer) => engine.views.keep(key, answer), () => {});
  return Promise.race([answered, new Promise<void>((done) => setTimeout(done, LONGEST))]);
}
