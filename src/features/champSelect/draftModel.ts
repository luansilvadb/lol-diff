// The draft as the screen shows it, live from champion select or set by hand, and as the engine
// reads it.
import { ROLES } from '../../core/data/types.ts';
import type { Draft } from '../../core/lcu/types.ts';
import type { DraftModel, DraftState, ManualDraft, Member, Source } from './types.ts';

const TEAM = ROLES.length;

// Without a choice of the player's, the screen follows the client.
export const sourceOf = (chosen: Source | null, inChampSelect: boolean): Source => chosen ?? (inChampSelect ? 'live' : 'manual');

const banSlots = (ids: string[]) => Array.from({ length: Math.max(TEAM, ids.length) }, (_, i) => ids[i] ?? null);
const known = (list: (string | null)[]) => list.filter((id): id is string => !!id);

// Without assigned roles (Practice Tool, custom games) the player plays the role chosen here
// and the other champions get inferred roles.
export function liveModel(d: Draft, manual: ManualDraft): DraftModel {
  const me = d.myTeam.find((m) => m.isMe);
  const myRole = (me && me.role) || manual.myRole;
  const ally = (m: Draft['myTeam'][number]): Member => {
    // The deduced lanes already leave the player's free, so they go before the client's.
    const other = d.allyRoles[m.cellId] || m.role;
    const role = m.isMe ? myRole : other !== myRole ? other : null;
    return { ...m, championId: m.championId || m.hoverId, hovering: !m.championId && !!m.hoverId, role, inferred: !m.isMe && !!role && role !== m.role };
  };
  return {
    live: true,
    allies: d.myTeam.map(ally),
    enemies: d.theirTeam.map((m) => ({ ...m, role: d.enemyRoles[m.cellId] || null, inferred: true })),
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

export const championIds = (list: Member[]) => known(list.map((m) => m.championId));

// The draft as the engine reads it.
export function draftInput(model: DraftModel, marked: string | null) {
  const seat = (m: Member) => ({ championId: m.championId || null, role: m.role || null, isMe: !!m.isMe, hovering: !!m.hovering });
  return {
    live: model.live, allies: model.allies.map(seat), enemies: model.enemies.map(seat),
    bans: model.bans, myRole: model.myRole, marked,
  };
}
