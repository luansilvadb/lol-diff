// The order in which the pieces of a screen come in: one after the other, but always within the
// same moment, whether they are five panels or a grid of a hundred champions.

// The longest step between two pieces, and the time by which the last one has started (seconds).
// What changes in place is being read already, so it must not leave a hole while it comes in.
const STEP = 0.045;
const SPREAD = { appear: 0.24, swap: 0.09 };

export function cascadeDelay(index: number, count: number, kind: keyof typeof SPREAD = 'appear'): number {
  return index * Math.min(STEP, SPREAD[kind] / Math.max(1, count - 1));
}

interface Box { top: number; bottom: number }

// The pieces inside the window, from a list in reading order. What is above or below is left
// alone: nobody sees it come in, and a long list stays cheap.
export function onScreen<T>(pieces: Iterable<T>, boxOf: (piece: T) => Box, height: number): T[] {
  const seen: T[] = [];
  for (const piece of pieces) {
    const { top, bottom } = boxOf(piece);
    // Side by side pieces may differ in height, so only a whole window further down ends it.
    if (top > height * 2) break;
    if (bottom > 0 && top < height) seen.push(piece);
  }
  return seen;
}

// Where a piece that comes from a CSS transform ends: the same one, doing nothing. Motion would
// read `none` as zero, which is no shift but is also no size at all.
export function atRest(transform: string): string {
  return transform.replace(/\([^)]*\)/, transform.startsWith('scale') ? '(1)' : '(0px)');
}
