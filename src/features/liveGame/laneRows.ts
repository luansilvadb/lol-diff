// Both teams side by side, lane against lane. Players the game gives no lane (custom games, the
// practice tool) are paired in order below the lanes, so nobody is left out.
import { ROLES } from '../../core/data/types.ts';
import type { LivePlayer } from '../../core/live/types.ts';
import type { LaneRow } from './types.ts';

export function laneRows(allies: LivePlayer[], enemies: LivePlayer[]): LaneRow[] {
  const ours = [...allies];
  const theirs = [...enemies];
  const take = (list: LivePlayer[], role: string) => {
    const i = list.findIndex((p) => p.position === role);
    return i < 0 ? null : list.splice(i, 1)[0];
  };
  const rows: LaneRow[] = ROLES.map((role) => ({ role, ally: take(ours, role), enemy: take(theirs, role) }))
    .filter((r) => r.ally || r.enemy);
  for (let i = 0; i < Math.max(ours.length, theirs.length); i += 1) rows.push({ role: null, ally: ours[i] ?? null, enemy: theirs[i] ?? null });
  return rows;
}

// Players in lane order (unknown lanes last), for lists of one team.
export const byLane = (players: LivePlayer[]) => [...players].sort((a, b) => laneIndex(a) - laneIndex(b));
const laneIndex = (p: LivePlayer) => (p.position ? ROLES.indexOf(p.position) : ROLES.length);
