// What the champion page builds for: the opponent, role and enemy team asked for that champion,
// or a fresh start in its main role when the target is about another one.
import type { Role } from '../../core/data/types.ts';
import type { BuildTarget } from './BuildService.ts';

export function pageTarget(target: BuildTarget, championId: string, positions: Role[]): BuildTarget {
  const asked = target.championId === championId;
  return {
    championId,
    enemyId: asked ? target.enemyId : null,
    role: (asked && target.role) || positions[0] || null,
    enemyIds: (asked && target.enemyIds) || [],
  };
}

// The laner counts as part of the enemy team.
export function buildQuery(target: BuildTarget & { championId: string }) {
  const enemyIds = [...new Set([...(target.enemyIds || []), ...(target.enemyId ? [target.enemyId] : [])])];
  return { championId: target.championId, enemyId: target.enemyId, enemyIds, role: target.role };
}
