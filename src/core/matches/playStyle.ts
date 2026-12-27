// How an account plays on Summoner's Rift, counted from its games: figures, with no word on whether
// they are good or bad.
import { average, groupBy, round, type GameRow } from './gameRows.ts';

export interface StyleFigure { key: string; value: number }

// Fewer games than this say little of how somebody plays.
const ENOUGH = 5;
const ENOUGH_LANE = 3;
const LANES = ['TOP', 'MIDDLE', 'BOTTOM'];

const percent = (share: number | null) => share && Math.round(share * 100);
const rounded = (value: number | null, digits: number) => value && round(value, digits);

export function playStyle(rows: GameRow[]): StyleFigure[] {
  const rift = rows.filter((r) => r.rift);
  if (rift.length < ENOUGH) return [];
  // Jungle and support are not expected to farm like a lane.
  const laners = rift.filter((r) => r.pos !== null && LANES.includes(r.pos));
  const counted: [string, number | null][] = [
    ['farm', laners.length < ENOUGH_LANE ? null : rounded(average(laners, (r) => r.csm), 1)],
    ['fights', rounded(average(rift, (r) => ((r.k + r.d) / r.duration) * 600), 1)],
    ['deaths', rounded(average(rift, (r) => r.d), 1)],
    ['kills', percent(average(rift, (r) => r.kp))],
    ['damage', percent(average(rift, (r) => r.share))],
    ['vision', rounded(average(rift, (r) => r.vpm), 2)],
    ['champions', groupBy(rift, (r) => r.champ).length],
  ];
  return counted.flatMap(([key, value]) => (value === null ? [] : [{ key, value }]));
}
