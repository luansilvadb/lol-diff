// The draft as the champion select screen keeps and shows it.
import type { Role } from '../../core/data/types.ts';

export type Source = 'live' | 'manual';
export type Side = 'ally' | 'enemy';

// The draft set by hand (every team slot is a lane, in ROLES order) and the player's role.
export interface ManualDraft {
  myTeam: (string | null)[];
  theirTeam: (string | null)[];
  myBans: (string | null)[];
  theirBans: (string | null)[];
  myRole: Role;
  // The enemy the player marked as lane opponent in champion select; by hand it is whoever
  // holds the slot of the player's lane.
  opponent: string | null;
}

export interface DraftState extends ManualDraft {
  // The origin the player chose; null follows the client (live while there is a champion select).
  source: Source | null;
  // The counter-pick the player clicked, shown while they have no champion of their own.
  preview: string | null;
}

export interface Member {
  cellId: number;
  championId: string | null;
  role: Role | null;
  isMe?: boolean;
  // The champion is only pointed at: it may still be another.
  hovering?: boolean;
  locked?: boolean;
  inferred?: boolean;
  spells?: [number, number] | null;
}

export interface DraftModel {
  live: boolean;
  allies: Member[];
  enemies: Member[];
  // Per team, in slot order (null: not banned yet).
  allyBans: (string | null)[];
  enemyBans: (string | null)[];
  // Both teams, for the engine.
  bans: string[];
  myRole: Role;
  roleFixed: boolean;
}

// The slot the champion selector is filling.
export interface Target {
  kind: 'pick' | 'ban';
  side: Side;
  index: number;
}
