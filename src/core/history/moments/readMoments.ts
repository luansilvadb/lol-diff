// A saved file of moments, or null when there is nothing to read in it: empty, damaged, or
// written in a format this version does not know.
import type { ItemQuestion } from '../../recommendation/generatedTypes.ts';
import { MOMENTS_VERSION, READ_VERSIONS, type Advised, type Moment, type MomentsFile } from './types.ts';

export function readMoments(text: string | null): MomentsFile | null {
  if (!text) return null;
  try {
    const file = JSON.parse(text);
    const known = READ_VERSIONS.includes(file?.version) && file.match && Array.isArray(file.moments);
    // A match gone on with after an update is written on in the format of this version.
    return known ? withStates({ ...file, version: MOMENTS_VERSION }) : null;
  } catch {
    return null;
  }
}

// A moment written without its state has that of the one before (writeMoments), and a
// recommendation without its question that of the one before it.
function withStates(file: MomentsFile): MomentsFile {
  let state: Partial<Moment> = {};
  let question: ItemQuestion | undefined;
  file.moments = file.moments.map((moment) => {
    const told = moment.advice as (Advised & { sameQuestion?: true }) | undefined;
    if (told?.sameQuestion) {
      delete told.sameQuestion;
      told.question = question;
    }
    if (told) question = told.question;
    const { why, advice, buildGold, ...own } = moment;
    if (!own.me) return { ...state, ...moment } as Moment;
    state = own;
    return moment;
  });
  return file;
}
