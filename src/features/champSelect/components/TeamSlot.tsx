// One lane of a team: the champion, who holds it and what clicking it does (by hand: choose the
// champion; in champion select: mark an enemy as the lane opponent).
import type { Role } from '../../../core/data/types.ts';
import { championBrief } from '../../../core/engine/team/briefs.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import { targetId } from '../picker.ts';
import { describeSlot, type SlotFacts } from '../slotView.ts';
import { SlotFace } from './SlotFace.tsx';

interface Props extends SlotFacts { role: Role; index: number; onSelect?: () => void }

export function TeamSlot({ role, index, onSelect, ...facts }: Props) {
  const t = useT();
  const data = useGameData();
  const { side, champion, live, member } = facts;
  const view = describeSlot(facts);
  const lane = t(`role.${role}`);
  const named = champion ? data.champName(champion) : '';
  const content = (
    <>
      <SlotFace id={champion} ring={view.ring} canFill={!live} faded={!!member?.hovering} brief={championBrief(champion ? data.db.byId[champion] : null)} />
      <span className="draft-slot-text">
        <strong className={`tone-${view.tone}`}>{view.nameKey ? t(view.nameKey) : named}</strong>
        <span>{view.lineKey ? t(view.lineKey, { role: lane, champion: named }) : lane}</span>
      </span>
    </>
  );
  const id = targetId({ kind: 'pick', side, index });
  if (!onSelect) return <div className="draft-slot" id={id}>{content}</div>;
  const label = t('draft.slotAria', { team: t(side === 'ally' ? 'draft.allies' : 'draft.enemy'), role: lane, champion: named || t('draft.empty') });
  return (
    <button type="button" className="draft-slot" id={id} onClick={onSelect} aria-pressed={live ? facts.opponent : undefined}
      aria-label={`${label}. ${t(live ? 'draft.setOpponent' : 'draft.chooseChampion')}`}>
      {content}
    </button>
  );
}
