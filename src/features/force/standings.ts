// The list of a lane, from the file of the base: nothing of a lane that was not proven, and nothing
// at all when the file is missing or is not the one this screen was drawn for.
import { ROLES, type ChampionForce, type Force, type Role } from '../../core/data/types.ts';
import { tierOf, type Tier } from './tiers.ts';

export interface Standing extends ChampionForce { id: string; tier: Tier; place: number }

interface Base { force: Force | null; champ: (id: string) => object | null }

// The texts and the drawing speak of four moments.
const MOMENTS = 4;
const record = (value: unknown): value is Record<string, unknown> => !!value && typeof value === 'object' && !Array.isArray(value);
const finite = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value);

function readable(value: unknown): value is ChampionForce {
  if (!record(value) || !Array.isArray(value.moments) || value.moments.length !== MOMENTS) return false;
  const numbers = [value.mean, value.margin, value.beats, value.faced, value.fights];
  return numbers.every(finite) && value.moments.every((one) => Array.isArray(one) && one.length === 2 && one.every(finite));
}

export function standings(base: Base, role: Role): Standing[] {
  const { force } = base;
  const minutes = force?.minutes;
  const lanes = record(force?.lanes) ? force.lanes as Record<string, unknown> : null;
  const lane = Array.isArray(minutes) && minutes.length === MOMENTS && minutes.every(finite) && lanes
    ? lanes[role.toLowerCase()]
    : null;
  if (!record(lane) || lane.proven !== true) return [];
  const champions = record(lane.champions) ? lane.champions as Record<string, unknown> : {};
  return Object.entries(champions)
    // A champion newer or older than the base has no face or name to show.
    .filter((entry): entry is [string, ChampionForce] => !!base.champ(entry[0]) && readable(entry[1]))
    .sort(([, a], [, b]) => b.mean - a.mean)
    .map(([id, c], i) => ({ ...c, id, tier: tierOf(c), place: i + 1 }));
}

export const provenLanes = (base: Base): Role[] => ROLES.filter((role) => standings(base, role).length);
export const hasForce = (base: Base): boolean => provenLanes(base).length > 0;

// Keeps a lane where everybody is alike from looking like one of extremes.
const LEAST = 4;
const farthest = (list: ChampionForce[], of: (value: number, margin: number) => number) =>
  Math.max(LEAST, ...list.flatMap((c) => c.moments.map(([value, margin]) => of(Math.abs(value), margin))));

// The ends of the two scales, the same for the whole lane so that champions can be compared: the
// chart has room for the margins, the small bars of the list draw none.
export const reachOf = (list: ChampionForce[]): number => farthest(list, (value, margin) => value + margin);
export const peakOf = (list: ChampionForce[]): number => farthest(list, (value) => value);
