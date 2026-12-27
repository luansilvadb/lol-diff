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

export function confidenceOf(verdict: Verdict, items: Figure | null | undefined, runes?: Figure | null): number | null {
  if (verdict === 'measuring' || !edge(items)) return null;
  const one = part(items) ?? 50;
  const other = edge(runes) ? part(runes) : null;
  if (verdict === 'passes') return Math.min(99, Math.max(98, one, other ?? 0));
  if (verdict === 'loses') return Math.max(1, Math.min(2, one, other ?? 2));
  const wins = items.wins + (edge(runes) ? runes.wins : 0);
  const margin = Math.hypot(items.margin, edge(runes) ? runes.margin : 0);
  return Math.max(3, Math.min(97, part({ wins, margin }) ?? 50));
}
