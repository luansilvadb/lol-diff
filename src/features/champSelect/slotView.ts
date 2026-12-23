// What a team slot says and how it is lit.
import type { Member, Side } from './types.ts';

export interface SlotFacts {
  side: Side;
  live: boolean;
  member: Member | null;
  // The champion drawn in the slot (in champion select the player's shows the one in focus).
  champion: string | null;
  mine: boolean;
  opponent: boolean;
  // The champion selector is filling this slot.
  target: boolean;
}

export interface SlotView {
  // null: the champion's own name.
  nameKey: string | null;
  // null: the lane alone. Its {role} and {champion} are filled by the view.
  lineKey: string | null;
  tone: 'text' | 'soft' | 'enemy';
  ring: 'target' | 'opponent' | 'mine' | 'mine-empty' | 'filled' | 'none';
}

function nameKey({ target, mine, champion, live, member }: SlotFacts): string | null {
  if (target) return 'draft.picking';
  if (mine) return 'draft.you';
  if (champion) return null;
  if (!live) return 'draft.choose';
  return member ? 'draft.picking' : 'draft.empty';
}

function lineKey({ side, target, mine, champion, live, member, opponent }: SlotFacts): string | null {
  if (target) return null;
  if (mine) {
    if (!live) return champion ? 'draft.slotMine' : 'draft.slotChoose';
    return member?.locked && champion ? 'draft.slotMine' : 'draft.slotPicking';
  }
  if (opponent) return 'draft.slotOpponent';
  // Champion select hides the enemy lanes; an ally lane is deduced only in custom games.
  return live && champion && member?.inferred ? 'draft.slotInferred' : side === 'ally' && member?.hovering ? 'draft.slotIntent' : null;
}

function ring({ target, opponent, mine, champion, live }: SlotFacts): SlotView['ring'] {
  if (target) return 'target';
  if (opponent) return 'opponent';
  if (mine) return champion || live ? 'mine' : 'mine-empty';
  return champion ? 'filled' : 'none';
}

export function describeSlot(facts: SlotFacts): SlotView {
  const tone = facts.opponent ? 'enemy' : facts.champion || facts.mine || facts.target ? 'text' : 'soft';
  return { nameKey: nameKey(facts), lineKey: lineKey(facts), tone, ring: ring(facts) };
}
