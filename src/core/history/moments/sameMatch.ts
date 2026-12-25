// Whether two sightings are of one match. The app is not told an id for it while it runs, so it
// goes by the player's champion and side, a game clock that did not go back and about the same
// wall clock at game time zero (which a pause moves only little by little between polls).
import type { MomentsFile } from './types.ts';

const CLOCK_DRIFT_MS = 5 * 60_000;
const REWIND_SECONDS = 30;

type Sighting = Pick<MomentsFile['match'], 'championId' | 'team' | 'clock' | 'duration'>;

export const sameMatch = (before: Sighting, after: Sighting): boolean =>
  before.championId === after.championId && before.team === after.team
  && after.duration >= before.duration - REWIND_SECONDS && Math.abs(after.clock - before.clock) < CLOCK_DRIFT_MS;
