// The draft as the screen shows it, live from champion select or set by hand, and as the engine
// reads it.
import { ROLES } from '../../core/data/types.ts';
import type { Draft, DraftMember } from '../../core/lcu/types.ts';
import type { DraftModel, DraftState, ManualDraft, Member, Source } from './types.ts';

const TEAM = ROLES.length;

// Without a choice of the player's, the screen follows the client.
export const sourceOf = (chosen: Source | null, inChampSelect: boolean): Source => chosen ?? (inChampSelect ? 'live' : 'manual');

const banSlots = (ids: string[]) => Array.from({ length: Math.max(TEAM, ids.length) }, (_, i) => ids[i] ?? null);
const known = (list: (string | null)[]) => list.filter((id): id is string => !!id);
const seated = (m: DraftMember) => ({ ...m, championId: m.championId || m.hoverId, hovering: !m.championId && !!m.hoverId });

// Without assigned roles (Practice Tool, custom games) the player plays the role chosen here
// and the other champions get inferred roles.
export function liveModel(d: Draft, manual: ManualDraft): DraftModel {
  const me = d.myTeam.find((m) => m.isMe);
  const myRole = (me && me.role) || manual.myRole;
  const ally = (m: DraftMember): Member => {
    // The deduced lanes already leave the player's free, so they go before the client's.
    const other = d.allyRoles[m.cellId] || m.role;
    const role = m.isMe ? myRole : other !== myRole ? other : null;
    return { ...seated(m), role, inferred: !m.isMe && !!role && role !== m.role };
  };
  return {
    live: true,
    allies: d.myTeam.map(ally),
    enemies: d.theirTeam.map((m) => ({ ...seated(m), role: d.enemyRoles[m.cellId] || null, inferred: true })),
    allyBans: banSlots(d.myTeamBans),
    enemyBans: banSlots(d.theirTeamBans),
    bans: d.bans,
    myRole,
    roleFixed: !!(me && me.role),
  };
}

// The draft the screen is showing; no model: the live view without a champion select.
export function currentDraft(draft: Draft | null | undefined, state: DraftState): { source: Source; model: DraftModel | null } {
  const source = sourceOf(state.source, !!draft);
  return { source, model: source === 'manual' ? manualModel(state) : draft ? liveModel(draft, state) : null };
}

// A counter is clicked in champion select (by hand it takes the player's slot), so the draft
// set by hand never has it in focus.
export const previewOf = (model: DraftModel, preview: string | null) => (model.live ? preview : null);

export function manualModel(m: ManualDraft): DraftModel {
  return {
    live: false,
    allies: m.myTeam.map((id, i) => ({ cellId: i, championId: id, role: ROLES[i], isMe: ROLES[i] === m.myRole })),
    enemies: m.theirTeam.map((id, i) => ({ cellId: i, championId: id, role: ROLES[i] })),
    allyBans: m.myBans,
    enemyBans: m.theirBans,
    bans: [...new Set(known([...m.myBans, ...m.theirBans]))],
    myRole: m.myRole,
    roleFixed: false,
  };
}

const confirmed = (m: Member) => !!m.championId && !m.hovering;

export const championIds = (list: Member[]) => known(list.filter(confirmed).map((m) => m.championId));

// What somebody else points at: nobody's yet, and no suggestion for the player.
export const pointedAt = ({ allies, enemies }: DraftModel) =>
  new Set([...allies, ...enemies].filter((m) => m.hovering && !m.isMe).map((m) => m.championId));

// The draft as the engine reads it: whoever is confirmed, and the player, whose champion is what is
// asked about from the moment they point at it.
export function draftInput(model: DraftModel, marked: string | null) {
  const seats = (team: Member[]) => team.filter((m) => m.isMe || confirmed(m))
    .map((m) => ({ championId: m.championId || null, role: m.role || null, isMe: !!m.isMe, hovering: false }));
  return {
    live: model.live, allies: seats(model.allies), enemies: seats(model.enemies),
    bans: model.bans, myRole: model.myRole, marked,
  };
}

// The draft of an answer while the next one is on its way: who was confirmed in it stays as it was, and
// the others are as they are now. One confirmed since then is still pointed at, until its own answer.
export function meanwhile(answered: DraftModel, now: DraftModel): DraftModel {
  if (!answered.live || !now.live) return answered;
  const team = (before: Member[], after: Member[]) => before.map((seat) => {
    const current = confirmed(seat) ? null : after.find((m) => m.cellId === seat.cellId);
    return current ? { ...current, hovering: !!current.championId } : seat;
  });
  return { ...answered, allies: team(answered.allies, now.allies), enemies: team(answered.enemies, now.enemies) };
}
