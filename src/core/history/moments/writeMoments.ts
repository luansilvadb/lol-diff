// The text of a file of moments. Both screens answer about the same poll, so a recommendation
// often changes with the match standing still: such a moment is written as the change alone, and
// readMoments gives it the state back.
import type { Moment, MomentsFile } from './types.ts';

const stateOf = ({ why, advice, buildGold, ...state }: Moment) => JSON.stringify(state);

export function writeMoments(file: MomentsFile): string {
  const moments = file.moments.map((moment, i) => {
    const before = file.moments[i - 1];
    // The game time first: it tells most states apart without writing them out.
    if (before?.t !== moment.t || stateOf(before) !== stateOf(moment)) return moment;
    const { t, why, advice, buildGold } = moment;
    return { t, why, advice, buildGold };
  });
  return JSON.stringify({ ...file, moments });
}
