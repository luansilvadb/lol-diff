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

// Only a safety net, past the wait for a client slow with its rune pages (PATIENCE): by then the
// engine has answered, and a window it has not answered opens loading.
const LONGEST = 300;

// Ready with the first answer the screen would show: the whole one, or from a client slow with its
// rune pages the one whose build has its own runes.
export function prepare<T>(engine: EngineService, { key, ask }: Question<T>): Promise<void> {
  if (engine.views.peek(key) !== undefined) return Promise.resolve();
  return new Promise<void>((done) => {
    const hand = (answer: T) => { engine.views.hand(key, answer); done(); };
    setTimeout(done, LONGEST);
    // A failure is the screen's to show, when it asks for itself.
    ask(hand, undefined).then((answer) => { hand(answer); engine.views.keep(key, answer); }, () => done());
  });
}
