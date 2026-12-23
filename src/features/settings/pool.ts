// The champion pool per role and the champions offered to put in it.
import type { Role } from '../../core/data/types.ts';

export type Pool = Record<string, string[]>;

export interface PoolChoice { id: string; name: string; positions: Role[] }

export interface PoolFilter { query: string; role: Role; all: boolean; pool: string[] }

export function togglePool(pool: Pool, role: Role, id: string): Pool {
  const ids = pool[role] || [];
  return { ...pool, [role]: ids.includes(id) ? ids.filter((x) => x !== id) : [...ids, id] };
}

const plain = (text: string) => text.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');

// A search looks through everyone; without one, "all" shows everyone and otherwise the role's
// champions, plus those already in its pool so they can be taken out.
export function poolChoices<T extends PoolChoice>(champions: T[], { query, role, all, pool }: PoolFilter): T[] {
  const q = plain(query.trim());
  if (q) return champions.filter((c) => plain(c.name).includes(q) || plain(c.id).includes(q));
  if (all) return champions;
  return champions.filter((c) => c.positions.includes(role) || pool.includes(c.id));
}
