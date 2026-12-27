// A force.json for the tests and for looking at the screen, in the shape `coach force` writes. Its
// figures are made up from each champion's place in the list: they say nothing about the game.
import { ROLES, type ChampionForce, type Force, type Role } from '../../../src/core/data/types.ts';

const round = (v: number) => Math.round(v * 100) / 100;
// The same number between -1 and 1 for the same seed.
const noise = (seed: number) => { const x = Math.sin(seed * 127.1) * 43758.5453; return (x - Math.floor(x)) * 2 - 1; };

export const champion = (mean: number, margin: number, values: number[], more: Partial<ChampionForce> = {}): ChampionForce =>
  ({ mean, margin, moments: values.map((value) => [value, round(margin * 2)]), beats: 30, faced: 56, fights: 21000, ...more });

function madeUp(seed: number, faced: number): ChampionForce {
  const mean = noise(seed) * Math.abs(noise(seed + 0.5)) * 4;
  const values = [1, 2, 3, 4].map((moment) => round(mean + noise(seed + moment / 10) * 2.2));
  const beats = Math.round((faced * (mean + 5)) / 10);
  return champion(round(values.reduce((sum, value) => sum + value) / 4), 0.75, values, { beats, faced, fights: 18000 + Math.round(noise(seed + 0.7) * 4000) });
}

type Known = { id: string; positions: Role[] };

export function exampleForce(champions: Known[], proven: Role[]): Force {
  const laneOf = (role: Role, lane: number) => {
    const own = champions.filter(({ positions }) => positions.includes(role));
    return { proven: proven.includes(role), champions: Object.fromEntries(own.map(({ id }, i) => [id, madeUp(lane * 1000 + i + 1, own.length - 1)])) };
  };
  return { patch: '16.24', fights: 4_200_000, minutes: [10, 18, 26, 34], lanes: Object.fromEntries(ROLES.map((role, lane) => [role.toLowerCase(), laneOf(role, lane)])) };
}
