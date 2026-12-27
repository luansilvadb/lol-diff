// What the screens may read of the two files of the engine's measurements, force.json and
// progress.json: what has the right shape is kept, and nothing is filled in for the rest.
import { VERDICTS, type Force, type ProgressLane, type ProgressReading, type ProgressTier } from '../../core/data/types.ts';
import { finite, record } from '../../shared/lib/shape.ts';

const verdict = (value: unknown) => (VERDICTS as unknown[]).includes(value);
const figureOrNone = (value: unknown) => value === undefined || value === null || finite(value);
const day = (value: unknown) => typeof value === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(value) && !Number.isNaN(Date.parse(value));

// The past keeps a lane as [verdict, wins, margin, runes_wins, runes_margin].
function isLane(value: unknown): value is ProgressLane {
  if (Array.isArray(value)) return value.length === 5 && verdict(value[0]) && value.slice(1).every(figureOrNone);
  return record(value) && verdict(value.verdict) && finite(value.matches)
    && [value.wins, value.margin, value.runes_wins, value.runes_margin].every(figureOrNone);
}

const isTier = (value: unknown): value is ProgressTier => record(value) && [value.wins, value.margin, value.matches].every(finite);

// The entries of the right shape; none when it is not a record.
const only = <T>(value: unknown, is: (one: unknown) => one is T): Record<string, T> =>
  Object.fromEntries(Object.entries(record(value) ? value : {}).filter((entry): entry is [string, T] => is(entry[1])));

function readingOf(value: unknown): ProgressReading[] {
  if (!record(value) || !day(value.at) || !record(value.champions)) return [];
  const champions = Object.fromEntries(Object.entries(value.champions).map(([id, lanes]) => [id, only(lanes, isLane)]));
  const tiers = value.tiers === undefined ? {} : { tiers: only(value.tiers, isTier) };
  return [{ ...value, ...tiers, champions } as ProgressReading];
}

// Only a reading in full, which has its patch, can be the newest on screen: the shorter ones of
// the past count no matches, and would show as none played.
export function readingsOf(file: unknown): ProgressReading[] {
  const readings = record(file) && Array.isArray(file.readings) ? file.readings.flatMap(readingOf) : [];
  return readings.slice(0, readings.findLastIndex(({ patch }) => typeof patch === 'string') + 1);
}

// The lanes and champions of force.json are sifted one by one where the list is made
// (force/standings.ts); the rest of it is read as it is.
export function forceOf(file: unknown): Force | null {
  const whole = record(file) && typeof file.patch === 'string' && finite(file.fights) && Array.isArray(file.minutes) && record(file.lanes);
  return whole ? (file as unknown as Force) : null;
}
