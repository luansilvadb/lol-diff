// A team as five slots in lane order.
import { ROLES, type Role } from '../../core/data/types.ts';
import type { Member } from './types.ts';

export interface LaneSlot {
  role: Role;
  member: Member | null;
}

// Players keep their lane; those without one (or whose lane is taken) fill the free lanes in
// order; a lane nobody holds is an empty slot.
export function inLaneOrder(members: Member[]): LaneSlot[] {
  const slots: (Member | null)[] = ROLES.map(() => null);
  const rest: Member[] = [];
  for (const m of members) {
    const i = m.role ? ROLES.indexOf(m.role) : -1;
    if (i >= 0 && !slots[i]) slots[i] = m;
    else rest.push(m);
  }
  for (const m of rest) {
    const i = slots.indexOf(null);
    if (i >= 0) slots[i] = m;
  }
  return ROLES.map((role, i) => ({ role, member: slots[i] }));
}
