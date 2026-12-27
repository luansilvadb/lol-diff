// The ranks a reading has numbers for, the lowest first. A name that is not known here is not shown.
import type { ProgressReading, Verdict } from '../../core/data/types.ts';
import { verdictOfEdge, type Edge } from './verdict.ts';

const NAMES: Record<string, string> = {
  iron: 'rank.IRON', bronze: 'rank.BRONZE', silver: 'rank.SILVER', gold: 'rank.GOLD', platinum: 'rank.PLATINUM',
  emerald: 'rank.EMERALD', diamond: 'rank.DIAMOND', high: 'progress.tier.high', master: 'rank.MASTER',
  grandmaster: 'rank.GRANDMASTER', challenger: 'rank.CHALLENGER',
};

export interface TierRow extends Edge { id: string; label: string; verdict: Verdict }

export function tierRows({ tiers }: ProgressReading): TierRow[] {
  const found = Object.fromEntries(Object.entries(tiers ?? {}).map(([id, tier]) => [id.toLowerCase(), tier]));
  return Object.entries(NAMES).filter(([id]) => found[id]).map(([id, label]) => {
    const { wins, margin } = found[id];
    return { id, label, wins, margin, verdict: verdictOfEdge({ wins, margin }) };
  });
}
