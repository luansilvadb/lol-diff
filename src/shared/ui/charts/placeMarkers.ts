// Labels of the instants marked on a chart (dragons, barons): beside their line, to the right
// when there is room, on the first row where they cover no other one.

// Both as fractions of the plot's width.
export interface MarkerBox { x: number; width: number }

export interface Placement { side: 'left' | 'right'; row: number | null }

export function placeMarkers(boxes: MarkerBox[], rows: number): Placement[] {
  const taken: [number, number][][] = Array.from({ length: rows }, () => []);
  const out: Placement[] = boxes.map(() => ({ side: 'right', row: null }));
  boxes.map((b, i) => ({ ...b, i })).sort((a, b) => a.x - b.x).forEach(({ x, width, i }) => {
    const side = x + width <= 1 ? 'right' : 'left';
    const span: [number, number] = side === 'right' ? [x, x + width] : [x - width, x];
    const row = taken.findIndex((used) => used.every(([from, to]) => span[1] <= from || span[0] >= to));
    if (row >= 0) taken[row].push(span);
    // Without a free row the line stays, unlabelled: the reading names it on hover.
    out[i] = { side, row: row >= 0 ? row : null };
  });
  return out;
}
