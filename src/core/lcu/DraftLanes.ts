// The lanes of both teams of a champion select, deduced by the engine. Only the latest question
// is answered: a session or a chosen role that arrived meanwhile has its own.
import type { Role } from '../data/types.ts';
import type { RolePick } from '../recommendation/generatedTypes.ts';
import { allyPicks, enemyPicks, pointedPicks, type SessionDraft } from './champselect.ts';
import type { Draft, DraftMember } from './types.ts';

export type InferRoles = (teams: RolePick[][]) => Promise<Record<number, Role>[]>;

// Somebody pointing at a champion whose lane is not known.
const unplaced = (team: DraftMember[], lanes: Record<number, Role>) => team.some((m) => !m.championId && m.hoverId && !lanes[m.cellId]);

export class DraftLanes {
  private turn = 0;

  constructor(private readonly infer: InferRoles) {}

  // Answers still on the way are no longer wanted.
  drop() { this.turn += 1; }

  // Null when a later question took its place. `shown` is the draft on screen: the lanes of the
  // same champion select stand when the engine cannot answer.
  async of(session: SessionDraft, chosen: Role | null, shown: Draft | null): Promise<Pick<Draft, 'enemyRoles' | 'allyRoles'> | null> {
    const turn = ++this.turn;
    const teams = [session.theirTeam, session.myTeam];
    try {
      let lanes = await this.infer([enemyPicks(session.theirTeam), allyPicks(session.myTeam, chosen)]);
      if (teams.some((team, i) => unplaced(team, lanes[i]))) lanes = await this.infer(teams.map((team, i) => pointedPicks(team, lanes[i])));
      const [enemyRoles, allyRoles] = lanes;
      return turn === this.turn ? { enemyRoles, allyRoles } : null;
    } catch (error) {
      console.error('[engine]', error);
      if (turn !== this.turn) return null;
      const kept = shown?.gameId === session.gameId ? shown : null;
      return { enemyRoles: kept?.enemyRoles ?? {}, allyRoles: kept?.allyRoles ?? {} };
    }
  }
}
