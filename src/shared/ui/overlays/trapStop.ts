// Where Tab goes in a dialog of `count` stops with the focus on the stop `at` (-1: on none of
// them), so that it goes round inside; null lets the browser move on by itself.
export function trapStop(at: number, count: number, back: boolean): number | null {
  if (at < 0) return back ? count - 1 : 0;
  if (back) return at === 0 ? count - 1 : null;
  return at === count - 1 ? 0 : null;
}
