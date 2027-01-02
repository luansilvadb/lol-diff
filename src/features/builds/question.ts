// What a screen asks the engine, and asking it ahead of the screen that shows it.
import type { EngineService } from './EngineService.ts';

export interface Question<T> {
  // All the answer depends on.
  key: string;
  // `last` is what is on screen.
  ask: (last: T | undefined) => Promise<T>;
}

// Ready with the answer, so that the screen has it in its first frame. A failure is the screen's to
// show, when it asks for itself.
export const prepare = <T>(engine: EngineService, { key, ask }: Question<T>): Promise<void> =>
  engine.answers.ask(key, () => ask(undefined)).then(() => {}, () => {});
