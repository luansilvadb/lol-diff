// A saved file of moments, or null when there is nothing to read in it: empty, damaged, or
// written in a format this version does not know.
import { MOMENTS_VERSION, type Moment, type MomentsFile } from './types.ts';

export function readMoments(text: string | null): MomentsFile | null {
  if (!text) return null;
  try {
    const file = JSON.parse(text);
    return file?.version === MOMENTS_VERSION && file.match && Array.isArray(file.moments) ? withStates(file) : null;
  } catch {
    return null;
  }
}

// A moment written without its state has that of the one before (writeMoments).
function withStates(file: MomentsFile): MomentsFile {
  let state: Partial<Moment> = {};
  file.moments = file.moments.map((moment) => {
    const { why, advice, buildGold, ...own } = moment;
    if (!own.me) return { ...state, ...moment } as Moment;
    state = own;
    return moment;
  });
  return file;
}
