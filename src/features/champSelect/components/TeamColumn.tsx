// A team at one side of the screen: its five lanes in order, its bans and its plan.
import type { Composition } from '../../../core/engine/team/composition.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import { inLaneOrder } from '../laneOrder.ts';
import type { DraftModel, Side, Target } from '../types.ts';
import { BanRow } from './BanRow.tsx';
import { TeamPlan } from './TeamPlan.tsx';
import { TeamSlot } from './TeamSlot.tsx';

interface Props {
  side: Side;
  model: DraftModel;
  focus: string | null;
  opponent: string | null;
  composition: Composition | null;
  target: Target | null;
  onTarget: (target: Target) => void;
}

export function TeamColumn({ side, model, focus, opponent, composition, target, onTarget }: Props) {
  const t = useT();
  const service = useService(ChampSelectService);
  const ally = side === 'ally';
  const title = t(ally ? 'draft.allies' : 'draft.enemies');
  return (
    <section className={`draft-team ${side}`} aria-label={title}>
      <h2 className="cap">{title}</h2>
      {inLaneOrder(ally ? model.allies : model.enemies).map(({ role, member }, index) => {
        const mine = !!member?.isMe;
        // In champion select the player's slot previews the champion in focus.
        const champion = mine && model.live ? focus : member?.championId ?? null;
        const mark = model.live && !ally && champion ? () => service.setOpponent(champion) : undefined;
        const choose = model.live ? undefined : () => onTarget({ kind: 'pick', side, index });
        return (
          <TeamSlot key={role} side={side} role={role} index={index} live={model.live} member={member} champion={champion} mine={mine}
            opponent={!ally && !!champion && champion === opponent} target={target?.kind === 'pick' && target.side === side && target.index === index}
            onSelect={choose ?? mark} />
        );
      })}
      <BanRow side={side} bans={ally ? model.allyBans : model.enemyBans} target={target}
        onSelect={model.live ? undefined : (index) => onTarget({ kind: 'ban', side, index })} />
      <TeamPlan side={side} composition={composition} />
    </section>
  );
}
