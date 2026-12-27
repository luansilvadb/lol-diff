// Where each champion stands in the newest reading, and which of them the album shows.
import { ROLES, type ProgressLane, type ProgressReading, type Role, type Verdict } from '../../core/data/types.ts';
import { matches } from '../database/index.ts';
import { confidenceOf } from './confidence.ts';
import { edgeOf, runeEdgeOf, VERDICTS, verdictOf, waitOf } from './verdict.ts';

export type Filter = 'all' | Role | 'pool';
export const FILTERS: Filter[] = ['all', ...ROLES, 'pool'];

export type Pool = Record<string, string[]>;
export interface Champion { id: string; name: string; positions: Role[] }

export const hasProgress = (base: { progress: readonly ProgressReading[] } | null): boolean => !!base?.progress.length;

// A champion in one of its lanes; without one when no source has a lane for it yet.
export interface Picked { id: string; role: Role | null }

export interface Standing extends Picked {
  name: string;
  lane: ProgressLane | null;
  verdict: Verdict;
  confidence: number | null;
  // No match of the champion was measured, in any lane.
  unseen: boolean;
}

type CompactLane = [ProgressLane['verdict'], number | null, number | null, number | null, number | null];

export function laneIn(reading: ProgressReading, id: string, role: Role | null): ProgressLane | null {
  const found: unknown = role && reading.champions[id]?.[role.toLowerCase()];
  if (!found) return null;
  if (!Array.isArray(found)) return found as ProgressLane;
  const [verdict, wins, margin, runes_wins, runes_margin] = found as CompactLane;
  return { verdict, wins: wins ?? undefined, margin: margin ?? undefined, runes_wins: runes_wins ?? undefined, runes_margin: runes_margin ?? undefined, matches: 0 };
}

const matchesIn = (reading: ProgressReading, id: string, role: Role) => laneIn(reading, id, role)?.matches ?? 0;

// Whoever plays more than one lane is judged by the one most of the matches are in.
function mainRole({ id, positions }: Champion, reading: ProgressReading): Role | null {
  const measured = ROLES.filter((role) => matchesIn(reading, id, role) > 0);
  const most = measured.sort((a, b) => matchesIn(reading, id, b) - matchesIn(reading, id, a))[0];
  return most ?? positions[0] ?? null;
}

export function standingIn(champion: Champion, reading: ProgressReading, role: Role | null): Standing {
  const { id, name } = champion;
  const lane = laneIn(reading, id, role);
  const unseen = !ROLES.some((one) => matchesIn(reading, id, one) > 0);
  const verdict = verdictOf(lane);
  return { id, name, role, lane, verdict, confidence: confidenceOf(verdict, edgeOf(lane), runeEdgeOf(lane)), unseen };
}

const winsOf = (one: Standing) => edgeOf(one.lane)?.wins ?? 0;
const shareOf = (one: Standing) => waitOf(one.lane)?.share ?? 0;

// The best first; of those still measured, the nearest to an answer.
function byStanding(a: Standing, b: Standing): number {
  const confidence = (b.confidence ?? -1) - (a.confidence ?? -1);
  const verdict = VERDICTS.indexOf(a.verdict) - VERDICTS.indexOf(b.verdict);
  const number = a.verdict === 'measuring' ? shareOf(b) - shareOf(a) : winsOf(b) - winsOf(a);
  return confidence || verdict || number || a.name.localeCompare(b.name);
}

function chosen(champions: Champion[], reading: ProgressReading, filter: Filter, pool: Pool): Standing[] {
  if (filter === 'all') return champions.map((one) => standingIn(one, reading, mainRole(one, reading)));
  const roles = filter === 'pool' ? ROLES : [filter];
  const plays = (one: Champion, role: Role) => (filter === 'pool'
    ? !!pool[role]?.includes(one.id)
    : one.positions.includes(role) || !!laneIn(reading, one.id, role));
  return roles.flatMap((role) => champions.filter((one) => plays(one, role)).map((one) => standingIn(one, reading, role)));
}

// One entry a champion for everybody; by lane and in the pool, one in each lane it is played in.
export function standings(champions: Champion[], reading: ProgressReading, filter: Filter = 'all', pool: Pool = {}): Standing[] {
  return chosen(champions, reading, filter, pool).sort(byStanding);
}

export const search = (list: Standing[], query: string) => list.filter((one) => matches(query, one.name, one.id));

export function countVerdicts(list: Standing[]): Record<Verdict, number> {
  const count = { passes: 0, ties: 0, loses: 0, measuring: 0 };
  for (const one of list) count[one.verdict] += 1;
  return count;
}
