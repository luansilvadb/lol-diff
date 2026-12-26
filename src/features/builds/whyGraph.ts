// The drawing behind a "?": what of the match weighed, the kinds of fight and what the item does, in
// three columns joined by lines. Every weight is a share of what the item gives (0 to 1), as the
// engine measured it: a line's is what goes away in that kind of fight without the enemy or the
// effect, which may be nothing however much both of its ends weigh.
import type { WhyCard } from '../../core/recommendation/generatedTypes.ts';

// Below this something hardly counted, and stays unlit.
export const LITTLE = 0.08;
export const FIGHTS = ['lane', 'encounter', 'team'] as const;

const ROW = 40;
const LEAST = 240;
// Where the nodes of each column stand, in % of the width: names go on the outside.
export const COLUMNS = [33, 50, 67] as const;

export interface Placed<T> { of: T; weight: number; lit: boolean; y: number }
export interface Line { key: string; d: string; weight: number; lit: boolean; kind: string }
type Factor = WhyCard['factors'][number];
type Part = WhyCard['parts'][number];

export interface WhyDrawing {
  height: number;
  factors: Placed<Factor>[];
  fights: Placed<(typeof FIGHTS)[number]>[];
  parts: Placed<Part>[];
  lines: Line[];
}

// Evenly down the column, in % of its height.
function place<T>(all: T[], weightOf: (of: T, i: number) => number): Placed<T>[] {
  return all.map((of, i) => {
    const weight = weightOf(of, i);
    return { of, weight, lit: weight >= LITTLE, y: (100 * (i + 0.5)) / all.length };
  });
}

function path(column: 0 | 1, a: Placed<unknown>, b: Placed<unknown>): string {
  const [from, to] = [COLUMNS[column], COLUMNS[column + 1]];
  const [near, far] = [from + (to - from) * 0.45, to - (to - from) * 0.45];
  return `M${from} ${a.y}C${near} ${a.y} ${far} ${b.y} ${to} ${b.y}`;
}

const line = (key: string, kind: string, weight: number, d: string): Line => ({ key, kind, weight, lit: weight >= LITTLE, d });

export function drawWhy(card: WhyCard): WhyDrawing {
  const factors = place(card.factors, (factor) => factor.weight);
  const fights = place([...FIGHTS], (_, i) => card.fights[i]);
  const parts = place(card.parts, (part) => part.weight);
  const lines = [
    ...factors.flatMap((factor, i) => fights.map((fight, j) => line(`m${i}-${j}`, factor.of.kind, factor.of.fights[j], path(0, factor, fight)))),
    ...fights.flatMap((fight, i) => parts.map((part, j) => line(`i${i}-${j}`, 'part', part.of.fights[i], path(1, fight, part)))),
  ];
  // The heavier over the lighter.
  lines.sort((a, b) => a.weight - b.weight);
  return { height: Math.max(LEAST, ROW * Math.max(factors.length, parts.length)), factors, fights, parts, lines };
}
