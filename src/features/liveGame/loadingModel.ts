// Who sits where on the loading screen: the player's side on top, both teams in lane columns
// and the lane opponent. Without a known account the sides are blue and red, as in the client.
import { ROLES, type Role } from '../../core/data/types.ts';
import type { RosterEntry } from '../../core/lcu/types.ts';

export interface LoadingSides {
  me: RosterEntry | null;
  // The player's team (blue without a known account) and the other one.
  first: RosterEntry[];
  second: RosterEntry[];
  opponent: RosterEntry | null;
}

export interface Lane {
  // null when nobody in the column has the column's role.
  role: Role | null;
  first: RosterEntry | null;
  second: RosterEntry | null;
  mine: boolean;
}

export function loadingSides(roster: RosterEntry[], puuid: string | null | undefined): LoadingSides {
  const me = roster.find((p) => !!puuid && p.puuid === puuid) ?? null;
  const mine = me ? me.team : 'ORDER';
  const first = roster.filter((p) => p.team === mine);
  const second = roster.filter((p) => p.team !== mine);
  const opponent = me?.position ? second.find((p) => p.position === me.position) ?? null : null;
  return { me, first, second, opponent };
}

// One seat per role; players without a role, or sharing one, take the free seats.
function seats(team: RosterEntry[]): (RosterEntry | null)[] {
  const taken: (RosterEntry | null)[] = ROLES.map(() => null);
  const rest = team.filter((p) => {
    const i = p.position ? ROLES.indexOf(p.position) : -1;
    if (i < 0 || taken[i]) return true;
    taken[i] = p;
    return false;
  });
  for (const p of rest) {
    const free = taken.indexOf(null);
    if (free >= 0) taken[free] = p;
    else taken.push(p);
  }
  return taken;
}

export function laneColumns({ me, first, second }: LoadingSides): Lane[] {
  const a = seats(first);
  const b = seats(second);
  const anyRole = [...first, ...second].some((p) => p.position);
  return Array.from({ length: Math.max(a.length, b.length) }, (_, i) => {
    const [top, bottom] = [a[i] ?? null, b[i] ?? null];
    const role = ROLES[i] ?? null;
    // An empty column keeps its role, unless the match has no roles at all.
    const named = top || bottom ? [top, bottom].some((p) => p?.position === role) : anyRole;
    return { role: named ? role : null, first: top, second: bottom, mine: !!me && (top === me || bottom === me) };
  });
}
