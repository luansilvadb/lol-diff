// The draft as the screen shows it: live from champion select or set by hand, the lane
// opponent, and the queries for counter-picks, team notes and the rune guide.
import { ROLES } from '../../core/data/types.ts';
import type { RuneGuideQuery } from '../../core/engine/runes.ts';
import type { TeamQuery } from '../../core/engine/team/teamNotes.ts';
import type { Build } from '../../core/engine/types.ts';
import type { Draft } from '../../core/lcu/types.ts';
import type { GameData } from '../database/index.ts';
import type { DraftModel, ManualDraft, Member, Source } from './types.ts';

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

export function opponentOf(data: GameData, model: DraftModel, override: string | null): string | null {
  // By hand, the enemy slot of the player's lane is the opponent.
  if (!model.live) return model.enemies.find((x) => x.role === model.myRole)?.championId ?? null;
  if (override && model.enemies.some((e) => e.championId === override)) return override;
  const e = model.enemies.find((x) => x.championId && x.role === model.myRole);
  if (!e || !e.championId) return null;
  // While enemies are still picking, an off-role guess (Teemo jungle) is not shown as the opponent.
  const rates = data.champ(e.championId)?.positionRates;
  const complete = model.enemies.filter((x) => x.championId).length === TEAM;
  return complete || !rates || (rates[model.myRole] || 0) > 0 ? e.championId : null;
}

export const championIds = (list: Member[]) => known(list.map((m) => m.championId));

export function counterQuery(model: DraftModel, opponent: string | null) {
  const picked = [...championIds(model.allies), ...championIds(model.enemies)];
  return {
    role: model.myRole,
    enemyId: opponent,
    allyIds: championIds(model.allies.filter((a) => !a.isMe && !a.hovering)),
    enemyIds: championIds(model.enemies),
    excludeIds: [...picked.filter((id) => !model.allies.some((a) => a.isMe && a.championId === id)), ...model.bans],
    useClient: model.live,
    limit: 12,
  };
}

// `mine` is the champion the notes are written for: the player's own, or the one in focus.
export function teamQuery(model: DraftModel, mine: string | null): TeamQuery {
  const pick = (m: Member) => ({ championId: m.championId || null, role: m.role || null });
  return { me: { championId: mine, role: model.myRole }, allies: model.allies.filter((a) => !a.isMe).map(pick), enemies: model.enemies.map(pick) };
}

// The tip for the recommended keystone and the lane opponent's typical keystone (no enemy runes in Draft).
export function draftGuideQuery(build: Build, model: DraftModel, opponent: string | null): RuneGuideQuery {
  return { keystones: build.runes ? [build.runes.selectedPerkIds[0]] : [], enemies: opponent ? [{ championId: opponent, role: model.myRole }] : [] };
}
