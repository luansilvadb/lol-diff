// The text of a file of moments. Both screens answer about the same poll, so a recommendation
// often changes with the match standing still: such a moment is written as the change alone, and
// readMoments gives it the state back. The questions behind the recommendations are most of a match
// told over and over, and only what changed from one to the next is written.
import type { ItemQuestion } from '../../recommendation/generatedTypes.ts';
import { changes } from './changes.ts';
import type { Advised, Moment, MomentsFile } from './types.ts';

const stateOf = ({ why, advice, buildGold, ...state }: Moment) => JSON.stringify(state);

// `asked`: the question of the recommendation before.
function shorter(advice: Advised, asked: ItemQuestion | undefined) {
  const { question, ...told } = advice;
  return asked && question ? { ...told, changed: changes(asked, question) ?? {} } : advice;
}

export function writeMoments(file: MomentsFile): string {
  let asked: ItemQuestion | undefined;
  const moments = file.moments.map((moment, i) => {
    const { t, why, buildGold } = moment;
    const advice = moment.advice && shorter(moment.advice, asked);
    if (moment.advice) asked = moment.advice.question;
    const before = file.moments[i - 1];
    // The game time first: it tells most states apart without writing them out.
    if (before?.t !== moment.t || stateOf(before) !== stateOf(moment)) return advice ? { ...moment, advice } : moment;
    return { t, why, advice, buildGold };
  });
  return JSON.stringify({ ...file, moments });
}
