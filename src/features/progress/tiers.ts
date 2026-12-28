// The ranks a reading has numbers for, the lowest first. A name that is not known here is not shown.
// The whole of the reading has no row: it would be read as answering for ranks nobody measured.
import type { ProgressReading, Verdict } from '../../core/data/types.ts';
import { confidenceOf } from './confidence.ts';
import { verdictOfEdge, type Edge } from './verdict.ts';

const NAMES: Record<string, string> = {
  iron: 'rank.IRON', bronze: 'rank.BRONZE', silver: 'rank.SILVER', gold: 'rank.GOLD', platinum: 'rank.PLATINUM',
  emerald: 'rank.EMERALD', diamond: 'rank.DIAMOND', high: 'progress.tier.high', master: 'rank.MASTER',
  grandmaster: 'rank.GRANDMASTER', challenger: 'rank.CHALLENGER',
};

export interface TierRow { id: string; label: string; verdict: Verdict; confidence: number | null }

function row(id: string, label: string, { wins, margin }: Edge): TierRow {
  const verdict = verdictOfEdge({ wins, margin });
  return { id, label, verdict, confidence: confidenceOf(verdict, { wins, margin }) };
}

export function tierRows({ tiers }: ProgressReading): TierRow[] {
  const found = Object.fromEntries(Object.entries(tiers ?? {}).map(([id, tier]) => [id.toLowerCase(), tier]));
  return Object.entries(NAMES).filter(([id]) => found[id]).map(([id, label]) => row(id, label, found[id]));
}
