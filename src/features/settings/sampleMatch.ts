// The moment of the simulated match the widget sample shows: the player is level 13 with three
// items done, on the way to the fourth.
import type { Db } from '../../core/data/types.ts';
import * as demo from '../../core/demo/index.ts';
import { normalize } from '../../core/live/normalize.ts';
import type { PlayingGame } from '../../core/live/types.ts';

export const SAMPLE_TIME = 20 * 60;

export function sampleGame(db: Db): PlayingGame | null {
  const game = normalize(demo.snapshot(db, SAMPLE_TIME), db, demo.roster());
  return game.me ? { ...game, me: game.me } : null;
}
