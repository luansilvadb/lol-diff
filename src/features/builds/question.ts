// What a screen asks the engine, and working it out ahead of the screen that shows it.
import type { EngineService } from './EngineService.ts';

export type Publish<T> = (partial: T) => unknown;

export interface Question<T> {
  // All the answer depends on.
  key: string;
  // `publish` shows part of an answer while the rest is on the way, and says false when nobody looks
  // at it any more; `last` is what is on screen.
  ask: (publish: Publish<T>, last: T | undefined) => Promise<T>;
  // Other keys the same answer serves.
  alsoFor?: (answer: T) => string[];
  // An answer without what was asked: it is shown, and asked for again next time.
  failed?: (answer: T) => boolean;
}

// Only a safety net: by then the engine has answered, and a window it has not answered opens
// loading.
const LONGEST = 300;

// Ready with the first answer the screen would show, whole or not.
export function prepare<T>(engine: EngineService, { key, ask, failed }: Question<T>): Promise<void> {
  if (engine.views.peek(key) !== undefined) return Promise.resolve();
  return new Promise<void>((done) => {
    const hand = (answer: T) => { engine.views.hand(key, answer); done(); };
    setTimeout(done, LONGEST);
    // A failure is the screen's to show, when it asks for itself.
    ask(hand, undefined).then((answer) => { hand(answer); if (!failed?.(answer)) engine.views.keep(key, answer); }, () => done());
  });
}
