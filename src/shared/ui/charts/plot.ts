// Geometry of the charts that fill their box: positions are fractions of the plot (0 to 1) and
// paths live in a 1000 x 1000 space stretched to the element, so nothing is measured to draw.
import { ticks } from './chartLayout.ts';

export type Domain = [number, number];

export const PLOT = 1000;

export const fractionOf = (v: number, [min, max]: Domain) => (v - min) / Math.max(1e-9, max - min);
// Distance from the top of the plot, as CSS wants it.
export const topOf = (v: number, domain: Domain) => 1 - fractionOf(v, domain);

const at = (x: number, domain: Domain) => Math.round(fractionOf(x, domain) * PLOT * 10) / 10;
const high = (y: number, domain: Domain) => Math.round(topOf(y, domain) * PLOT * 10) / 10;

export function linePath(xs: number[], ys: number[], x: Domain, y: Domain, step = false): string {
  return xs.map((v, i) => {
    if (!i) return `M${at(v, x)} ${high(ys[i], y)}`;
    return step ? `H${at(v, x)}V${high(ys[i], y)}` : `L${at(v, x)} ${high(ys[i], y)}`;
  }).join('');
}

// The line closed down to zero: clipped above and below it, it fills each side in its colour.
export function areaPath(xs: number[], ys: number[], x: Domain, y: Domain): string {
  if (!xs.length) return '';
  return `${linePath(xs, ys, x, y)}L${at(xs[xs.length - 1], x)} ${high(0, y)}L${at(xs[0], x)} ${high(0, y)}Z`;
}

// The least a small lead is measured against, and the room kept past the largest one.
const LEAD_FLOOR = 1000;
const LEAD_ROOM = 1.2;

// Both sides to the same scale, each with the room its largest lead needs: a game only one side
// led fills the chart. The side that led by little keeps a quarter of it, where its label goes.
export function leadDomain(ys: number[]): Domain {
  const up = Math.max(0, ...ys);
  const down = Math.max(0, ...ys.map((v) => -v));
  const larger = Math.max(LEAD_FLOOR, up, down);
  const roomOf = (lead: number, other: number) => (lead >= other ? larger : lead && Math.max(lead, larger / 3)) * LEAD_ROOM;
  return [0 - roomOf(down, up), roomOf(up, down)];
}

// The floor keeps a chart that has nothing to show yet from drawing fractions of a kill.
export const fromZero = (ys: number[], floor = 4): Domain => [0, Math.max(floor, ...ys) * 1.1];

// Whole values only: what is charted is counted, and a rounded label would sit off its line.
export const valueTicks = ([min, max]: Domain, count = 4) => ticks(min, max, count).filter((v) => v >= min && v <= max && Number.isInteger(v));

// Where two end labels sit, as distances from the top like topOf gives: a line's height apart and
// both inside the plot, so they never run into the time axis under it.
export function endLabelTops(first: number, second: number, line = 0.11, lowest = 0.94): [number, number] {
  const gap = Math.max(0, line - Math.abs(first - second)) / 2;
  const up = first <= second ? 1 : -1;
  const a = first - gap * up;
  const b = second + gap * up;
  const over = Math.max(0, Math.max(a, b) - lowest);
  return [a - over, b - over];
}

// Round game times inside the range, leaving room for the label of the latest instant.
export function timeTicks([t0, t1]: Domain, count: number): number[] {
  const span = t1 - t0;
  const step = [30, 60, 120, 300, 600, 900, 1200].find((s) => span / s <= count) ?? 1800;
  const out: number[] = [];
  for (let t = Math.ceil(t0 / step) * step; t <= t1; t += step) if (fractionOf(t, [t0, t1]) < 0.9) out.push(t);
  return out;
}

// The point nearest to the cursor, given as a fraction of the plot's width.
export function nearestIndex(frac: number, xs: number[], x: Domain): number {
  let best = 0;
  for (let i = 1; i < xs.length; i += 1) if (Math.abs(fractionOf(xs[i], x) - frac) < Math.abs(fractionOf(xs[best], x) - frac)) best = i;
  return best;
}

// Where the keyboard takes the cursor; null hides it, undefined leaves the key to the page.
export function keyIndex(key: string, current: number | null, length: number): number | null | undefined {
  const last = length - 1;
  const from = current ?? last;
  const jump = Math.max(1, Math.round(length / 10));
  const steps: Record<string, number> = { ArrowLeft: from - 1, ArrowDown: from - 1, ArrowRight: from + 1, ArrowUp: from + 1, PageDown: from - jump, PageUp: from + jump, Home: 0, End: last };
  if (key === 'Escape') return null;
  return key in steps ? Math.min(last, Math.max(0, steps[key])) : undefined;
}
