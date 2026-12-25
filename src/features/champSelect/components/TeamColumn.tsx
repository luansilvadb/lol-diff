// A team at one side of the screen, which it comes in from: its five lanes in order, its bans and
// its plan.
import { useRef } from 'react';
import type { Brief, Composition } from '../../../core/recommendation/generatedTypes.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import { inLaneOrder } from '../laneOrder.ts';
import type { SlotFacts } from '../slotView.ts';
import type { DraftModel, Member, Side, Target } from '../types.ts';
import { BanRow } from './BanRow.tsx';
import { TeamPlan } from './TeamPlan.tsx';
import { TeamSlot } from './TeamSlot.tsx';

interface Props {
  side: Side;
  model: DraftModel;
  focus: string | null;
  opponent: string | null;
  composition: Composition | null;
  briefs: Record<string, Brief | null>;
  target: Target | null;
  onTarget: (target: Target) => void;
}

// What one lane's slot shows, as the draft stands.
function laneFacts(
  member: Member | null, index: number, { side, model, focus, opponent, target }: Omit<Props, 'composition' | 'briefs' | 'onTarget'>,
): Pick<SlotFacts, 'champion' | 'mine' | 'opponent' | 'target'> {
  const mine = !!member?.isMe;
  // In champion select the player's slot previews the champion in focus.
  const champion = mine && model.live ? focus : member?.championId ?? null;
  return {
    champion,
    mine,
    opponent: side !== 'ally' && !!champion && champion === opponent,
    target: target?.kind === 'pick' && target.side === side && target.index === index,
  };
}

export function TeamColumn({ side, model, focus, opponent, composition, briefs, target, onTarget }: Props) {
  const t = useT();
  const service = useService(ChampSelectService);
  const ally = side === 'ally';
  const title = t(ally ? 'draft.allies' : 'draft.enemies');
  const column = useRef<HTMLElement>(null);
  useEntrance(column, null, { from: `translateX(${ally ? -22 : 22}px)` });
  return (
    <section ref={column} className={`draft-team ${side}`} aria-label={title}>
      <h2 className="cap">{title}</h2>
      {inLaneOrder(ally ? model.allies : model.enemies).map(({ role, member }, index) => {
        const facts = laneFacts(member, index, { side, model, focus, opponent, target });
        const { champion } = facts;
        const mark = model.live && !ally && champion ? () => service.setOpponent(champion) : undefined;
        const choose = model.live ? undefined : () => onTarget({ kind: 'pick', side, index });
        const brief = (champion && briefs[champion]) || null;
        return <TeamSlot key={role} side={side} role={role} index={index} live={model.live} member={member} brief={brief} {...facts} onSelect={choose ?? mark} />;
      })}
      <BanRow side={side} bans={ally ? model.allyBans : model.enemyBans} target={target}
        onSelect={model.live ? undefined : (index) => onTarget({ kind: 'ban', side, index })} />
      <TeamPlan side={side} composition={composition} />
    </section>
  );
}
