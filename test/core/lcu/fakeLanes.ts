// The engine's lane deduction, simplified: assigned roles stand, the others take the first free
// lane their champion plays, else the first free one. The real rule is tested in Rust.
import { ROLES, type Db } from '../../../src/core/data/types.ts';
import type { InferRoles } from '../../../src/core/lcu/DraftLanes.ts';

export const fakeLanes = (db: Db): InferRoles => async (teams) => teams.map((team) => {
  const taken = new Set(team.map((p) => p.role));
  return Object.fromEntries(team.flatMap((p) => {
    if (p.role) return [[p.cellId, p.role]];
    const played = p.championId ? db.byId[p.championId]?.positions : undefined;
    const role = played && [...played, ...ROLES].find((r) => !taken.has(r));
    if (!role) return [];
    taken.add(role);
    return [[p.cellId, role]];
  }));
});
