// What a window opened from the loading screen is about, and what it shows of the answer on screen
// now: a window stays while the data under it changes, and closes when its subject is gone.
import type { AllyTip, Brief, EnemyKeystone, LoadingAnswer, TeamNotes } from '../../core/recommendation/generatedTypes.ts';
import type { RosterEntry } from '../../core/lcu/types.ts';
import type { LoadingSides } from './loadingModel.ts';

export type LoadingShown = LoadingSides & Pick<LoadingAnswer, 'notes' | 'keystone'> & { opponent: RosterEntry | null };

type PlayerSubject = { kind: 'player' } & Pick<RosterEntry, 'puuid' | 'team' | 'championId' | 'position'>;

export type DetailSubject = PlayerSubject | { kind: 'plan' } | { kind: 'tips' } | { kind: 'keystone'; championId: string };

export type Detail =
  | { kind: 'player'; player: RosterEntry; side: 'ally' | 'enemy'; me: boolean; brief: Brief | null; watch: EnemyKeystone | null }
  | { kind: 'plan'; composition: TeamNotes['composition'] }
  | { kind: 'tips'; allies: AllyTip[] }
  | { kind: 'keystone'; entry: EnemyKeystone };

export const playerSubject = ({ puuid, team, championId, position }: RosterEntry): DetailSubject =>
  ({ kind: 'player', puuid, team, championId, position });

// A bot has no account: it is who plays that champion in that seat.
const same = (p: RosterEntry, s: PlayerSubject) => (s.puuid
  ? p.puuid === s.puuid
  : !p.puuid && p.team === s.team && p.championId === s.championId && p.position === s.position);

export function detailOf({ me, first, second, opponent, notes, keystone }: LoadingShown, subject: DetailSubject): Detail | null {
  if (subject.kind === 'player') {
    const player = [...first, ...second].find((p) => same(p, subject));
    if (!player) return null;
    return {
      kind: 'player',
      player,
      side: first.includes(player) ? 'ally' : 'enemy',
      me: player === me,
      brief: player.championId ? notes.briefs[player.championId] ?? null : null,
      watch: player === opponent ? keystone : null,
    };
  }
  // The rest is what to remember, which the screen only has for a known player.
  if (!me) return null;
  if (subject.kind === 'plan') return notes.composition.allies ? { kind: 'plan', composition: notes.composition } : null;
  if (subject.kind === 'tips') return notes.allyTips.length ? { kind: 'tips', allies: notes.allyTips } : null;
  return keystone?.championId === subject.championId ? { kind: 'keystone', entry: keystone } : null;
}
