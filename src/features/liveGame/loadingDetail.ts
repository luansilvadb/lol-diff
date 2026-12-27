// Who a window opened from the loading screen is about: it stays while the roster under it changes,
// and closes when they are gone.
import type { RosterEntry } from '../../core/lcu/types.ts';
import type { LoadingSides } from './loadingModel.ts';

export type PlayerSubject = Pick<RosterEntry, 'puuid' | 'team' | 'championId' | 'position'>;

export interface Detail { player: RosterEntry; side: 'ally' | 'enemy'; me: boolean }

export const playerSubject = ({ puuid, team, championId, position }: RosterEntry): PlayerSubject => ({ puuid, team, championId, position });

// A bot has no account: it is who plays that champion in that seat.
const same = (p: RosterEntry, s: PlayerSubject) => (s.puuid
  ? p.puuid === s.puuid
  : !p.puuid && p.team === s.team && p.championId === s.championId && p.position === s.position);

export function detailOf({ me, first, second }: LoadingSides, subject: PlayerSubject): Detail | null {
  const player = [...first, ...second].find((p) => same(p, subject));
  return player ? { player, side: first.includes(player) ? 'ally' : 'enemy', me: player === me } : null;
}
