// Converts the raw /lol-champ-select/v1/session payload into a compact draft state
// (teams, positions, bans, current action) keyed by the database's champion ids.
import type { Db, Role } from '../data/types.ts';
import type { RolePick } from '../recommendation/generatedTypes.ts';
import type { RawJson } from '../shared/json.ts';
import type { Draft, DraftMember } from './types.ts';

const POSITION: Record<string, Role> = { top: 'TOP', jungle: 'JUNGLE', middle: 'MIDDLE', bottom: 'BOTTOM', utility: 'SUPPORT' };

// The draft without the inferred roles and rune page (LcuWatcher adds those).
export type SessionDraft = Omit<Draft, 'enemyRoles' | 'allyRoles' | 'myRunes'>;

// What the engine deduces the lanes of the allies from. The player holds the one the client
// assigned or, without it, the one chosen in Draft; the others share what is left, so nobody is
// deduced into the player's lane.
export function allyPicks(team: DraftMember[], chosen: Role | null): RolePick[] {
  const mine = team.find((m) => m.isMe)?.role || chosen;
  return team.map((m) => ({
    cellId: m.cellId,
    championId: m.championId || m.hoverId,
    role: m.isMe ? mine : m.role === mine ? null : m.role,
  }));
}

export const enemyPicks = (team: DraftMember[]): RolePick[] => team.map((m) => ({ cellId: m.cellId, championId: m.championId, role: m.role }));

export function normalizeSession(session: RawJson, db: Db): SessionDraft | null {
  if (!session || !session.myTeam) return null;
  const idOf = (key: number) => (key && db.byKey[key] ? db.byKey[key].id : null);
  const actions: RawJson[] = (session.actions || []).flat();

  const member = (m: RawJson, ally: boolean): DraftMember => ({
    cellId: m.cellId,
    championId: idOf(m.championId),
    hoverId: ally ? idOf(m.championPickIntent) : null,
    role: POSITION[m.assignedPosition] || null,
    isMe: ally && m.cellId === session.localPlayerCellId,
    spells: ally && m.cellId === session.localPlayerCellId ? [m.spell1Id, m.spell2Id] : null,
    locked: actions.some((a) => a.actorCellId === m.cellId && a.type === 'pick' && a.completed),
  });

  // Each team's bans: from the ban actions (by isAllyAction, or by the actor's cell without it)
  // and from the session's own lists.
  const myCells = new Set<number>(session.myTeam.map((m: RawJson) => m.cellId));
  const banActions = actions.filter((a) => a.type === 'ban' && a.completed && a.championId);
  const unique = (ids: (string | null)[]) => [...new Set(ids.filter((id): id is string => !!id))];
  const bansOf = (mine: boolean, listed: number[] = []) => unique([
    ...banActions.filter((a) => (a.isAllyAction ?? myCells.has(a.actorCellId)) === mine).map((a) => a.championId),
    ...listed,
  ].map(idOf));
  const myTeamBans = bansOf(true, session.bans?.myTeamBans);
  const theirTeamBans = bansOf(false, session.bans?.theirTeamBans);
  const current = actions.find((a) => a.isInProgress && a.actorCellId === session.localPlayerCellId);

  return {
    gameId: session.gameId,
    phase: session.timer ? session.timer.phase : null,
    myTeam: session.myTeam.map((m: RawJson) => member(m, true)),
    theirTeam: (session.theirTeam || []).map((m: RawJson) => member(m, false)),
    bans: unique([...myTeamBans, ...theirTeamBans]),
    myTeamBans,
    theirTeamBans,
    myAction: current ? { id: current.id, type: current.type } : null,
  };
}
