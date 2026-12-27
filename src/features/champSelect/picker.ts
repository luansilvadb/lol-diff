// The champion selector's list: search, lane filter, order by score and which are taken.
import { ROLES, type Role } from '../../core/data/types.ts';
import type { DraftModel, Target } from './types.ts';

export interface Pickable {
  id: string;
  name: string;
  positions: Role[];
}

export interface PickerQuery {
  text: string;
  // null: every lane.
  role: Role | null;
  // By champion id, in the lane of the slot; given when the slot is the player's own.
  scores: Record<string, number> | null;
  // The lane of the slot.
  lane?: Role | null;
}

export const fold = (text: string) => text.toLowerCase().normalize('NFD').replace(/\p{M}/gu, '').trim();

// A search looks in every lane and puts the names starting with it first; without one the
// lane filter applies, best score first when there are scores.
export function pickerList<T extends Pickable>(champions: T[], { text, role, scores, lane }: PickerQuery): T[] {
  const wanted = fold(text);
  if (wanted) {
    const starts = (c: T) => Number(fold(c.name).startsWith(wanted));
    return champions.filter((c) => fold(c.name).includes(wanted) || fold(c.id).includes(wanted)).sort((a, b) => starts(b) - starts(a));
  }
  const noted = (c: T) => !!scores && c.id in scores;
  // Whoever was measured in the lane belongs to it too, usual there or not: it is also suggested.
  const list = champions.filter((c) => !role || c.positions.includes(role) || (role === lane && noted(c)));
  if (!scores) return list;
  // Notes go below zero, and whoever has none comes after all of them.
  return [...list.filter(noted).sort((a, b) => scores[b.id] - scores[a.id]), ...list.filter((c) => !noted(c))];
}

export const isMySlot = (model: DraftModel, t: Target) => t.kind === 'pick' && t.side === 'ally' && ROLES[t.index] === model.myRole;

// The champion in the slot the selector is filling.
export function valueAt(model: DraftModel, t: Target): string | null {
  if (t.kind === 'ban') return (t.side === 'ally' ? model.allyBans : model.enemyBans)[t.index] ?? null;
  return (t.side === 'ally' ? model.allies : model.enemies)[t.index]?.championId ?? null;
}

// The champions picked or banned elsewhere; the one already in the slot stays available.
export function takenChampions(model: DraftModel, current: string | null): Set<string> {
  const all = [...model.allies.map((m) => m.championId), ...model.enemies.map((m) => m.championId), ...model.bans];
  return new Set(all.filter((id): id is string => !!id && id !== current));
}

export const firstFree = <T extends Pickable>(list: T[], taken: Set<string>) => list.find((c) => !taken.has(c.id)) ?? null;

export const targetId = (t: Target) => `draft-${t.kind}-${t.side}-${t.index}`;
