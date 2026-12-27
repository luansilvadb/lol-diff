// Made-up readings, for the tests alone: what the app shows is only ever measured.
import type { ProgressLane, ProgressReading, Verdict } from '../../../src/core/data/types.ts';
import type { Champion } from '../../../src/features/progress/standings.ts';

export const lane = (verdict: Verdict, wins: number, margin: number, matches = 1000, more: Partial<ProgressLane> = {}): ProgressLane =>
  ({ verdict, wins, margin, matches, ...more });

export const reading = (at: string, champions: ProgressReading['champions'], tiers: ProgressReading['tiers'] = {}): ProgressReading =>
  ({ at, patch: '9.1', matches: 5000, total: { wins: 0.5, margin: 0.4 }, tiers, champions });

// Annie passes in the middle and loses as a support, Olaf ties, Zac loses, Jinx has too few matches,
// nobody has tried what is said of Vi, and Zoe was never met.
export const CHAMPIONS: Champion[] = [
  { id: 'Annie', name: 'Annie', positions: ['MIDDLE', 'SUPPORT'] },
  { id: 'Jinx', name: 'Jinx', positions: ['BOTTOM'] },
  { id: 'Olaf', name: 'Olaf', positions: ['TOP'] },
  { id: 'Vi', name: 'Vi', positions: ['JUNGLE'] },
  { id: 'Zac', name: 'Zac', positions: ['JUNGLE'] },
  { id: 'Zoe', name: 'Zoé', positions: ['MIDDLE'] },
];

export const LATEST = reading('2027-02-10', {
  Annie: { middle: lane('passes', 2.34, 1.1, 9000), support: lane('loses', -3.2, 1.5, 4000) },
  Jinx: { bottom: lane('measuring', 2, 6, 500) },
  Olaf: { top: lane('ties', 0.4, 0.9, 7000), jungle: lane('ties', 0.1, 2.5, 800) },
  Vi: { jungle: lane('measuring', 5, 1, 9000, { untried: true }) },
  Zac: { jungle: lane('loses', -1.5, 1, 6000) },
}, { high: { wins: 0.3, margin: 0.6, matches: 4000 }, emerald: { wins: 1.44, margin: 0.5, matches: 1000 } });

export const BEFORE = reading('2027-01-10', {
  Annie: { middle: lane('ties', 0.94, 1.2, 8000), support: lane('loses', -3.2, 1.6, 3000) },
  Jinx: { bottom: lane('measuring', 1, 9, 200) },
  Olaf: { top: lane('ties', 0.41, 1, 6000) },
  Vi: { jungle: lane('passes', 5, 1, 8000) },
  Zac: { jungle: lane('loses', -1, 0.9, 5000) },
});
