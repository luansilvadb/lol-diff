// How much the observed parts support the engine build being better than the usual build.
import type { Verdict } from '../../core/data/types.ts';

export interface Figure { wins: number; margin: number }

function normal(z: number): number {
  if (z < 0) return 1 - normal(-z);
  const t = 1 / (1 + 0.2316419 * z);
  const tail = 0.3989422804 * Math.exp(-z * z / 2) * t * (
    0.319381530 + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429)))
  );
  return 1 - tail;
}

function part({ wins, margin }: Figure): number | null {
  if (!Number.isFinite(wins) || !Number.isFinite(margin)) return null;
  const z = margin > 0 ? 1.96 * wins / margin : (wins === 0 ? 0 : Math.sign(wins) * Infinity);
  return Math.max(1, Math.min(99, Math.round(normal(z) * 100)));
}

const edge = (value: Figure | null | undefined): value is Figure => !!value && Number.isFinite(value.wins) && Number.isFinite(value.margin);

// Only the parts that were measured count: either one alone is enough for a number.
export function confidenceOf(verdict: Verdict, items: Figure | null | undefined, runes?: Figure | null): number | null {
  const measured = [items, runes].filter(edge);
  if (verdict === 'measuring' || !measured.length) return null;
  const each = measured.map((one) => part(one) ?? 50);
  if (verdict === 'passes') return Math.min(99, Math.max(98, ...each));
  if (verdict === 'loses') return Math.max(1, Math.min(2, ...each));
  const wins = measured.reduce((sum, one) => sum + one.wins, 0);
  const margin = Math.hypot(...measured.map((one) => one.margin));
  return Math.max(3, Math.min(97, part({ wins, margin }) ?? 50));
}
