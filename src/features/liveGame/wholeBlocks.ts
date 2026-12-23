// Where to cut a scrolling list so that no block is left half hidden: the end of the last block
// that fits in the room, or all the room when not even one does.
export function wholeHeight(ends: number[], room: number): number {
  // Half a pixel of slack: a block that ends on the limit fits.
  const fitting = ends.filter((end) => end <= room + 0.5);
  return fitting.length ? Math.max(...fitting) : room;
}
