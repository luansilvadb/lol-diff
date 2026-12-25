// A saved file of moments, or null when there is nothing to read in it: emptied by a deletion,
// damaged, or written in a format this version does not know.
import { MOMENTS_VERSION, type MomentsFile } from './types.ts';

export function readMoments(text: string | null): MomentsFile | null {
  if (!text) return null;
  try {
    const file = JSON.parse(text);
    return file?.version === MOMENTS_VERSION && file.match && Array.isArray(file.moments) ? file : null;
  } catch {
    return null;
  }
}
