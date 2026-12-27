// Chooses the champion of one slot of the draft set by hand, in place of the champion in focus.
// Enter takes the first champion listed, Escape closes.
import { useEffect, useRef, useState } from 'react';
import { useIsPresent } from 'motion/react';
import * as m from 'motion/react-m';
import { ROLES, type Role } from '../../../core/data/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { LEAVE, OPEN } from '../../../shared/ui/motion/transitions.ts';
import { SearchField } from '../../../shared/ui/SearchField.tsx';
import { useGameData } from '../../database/index.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import { firstFree, isMySlot, pickerList, takenChampions, valueAt } from '../picker.ts';
import type { DraftModel, Target } from '../types.ts';
import { LaneFilter } from './LaneFilter.tsx';
import { PickerGrid } from './PickerGrid.tsx';
import { SelectorHead } from './SelectorHead.tsx';

interface Props { model: DraftModel; target: Target; scores: Record<string, number>; measured: ReadonlySet<string>; onClose: () => void }

export function ChampionSelector({ model, target, scores, measured, onClose }: Props) {
  const t = useT();
  const data = useGameData();
  const service = useService(ChampSelectService);
  const [text, setText] = useState('');
  const lane = target.kind === 'pick' ? ROLES[target.index] : null;
  const [role, setRole] = useState<Role | null>(lane);
  const current = valueAt(model, target);
  const mine = isMySlot(model, target);
  const champions = pickerList([...data.champions], { text, role, scores: mine ? scores : null, lane });
  const taken = takenChampions(model, current);
  const first = firstFree(champions, taken);
  // On its way out it answers nothing any more.
  const open = useIsPresent();
  const list = useRef<HTMLDivElement>(null);
  useEntrance(list, role, { items: '.draft-cell', from: 'scale(0.86)' });
  const place = (id: string | null) => {
    if (target.kind === 'ban') service.setBan(target.side, target.index, id);
    else if (target.side === 'ally') service.setAlly(target.index, id);
    else service.setEnemy(target.index, id);
    onClose();
  };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || !open) return;
      e.preventDefault();
      onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });
  return (
    <m.section className={cx('sup draft-picker', target.side)} aria-label={t('draft.chooseChampion')} inert={!open}
      initial={{ opacity: 0, y: 16 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: 8, transition: LEAVE }} transition={OPEN}>
      <SelectorHead target={target} mine={mine} filled={!!current} onClear={() => place(null)} onClose={onClose} />
      <SearchField label={t('draft.search')} value={text} onChange={setText} autoFocus
        onKeyDown={(e) => { if (e.key === 'Enter' && first) { e.preventDefault(); place(first.id); } }} />
      <LaneFilter value={text ? null : role} onChange={(r) => { setRole(r); setText(''); }} />
      <div ref={list} className="draft-picker-list">
        <PickerGrid champions={champions} taken={taken} marked={[current, text ? first?.id ?? null : null]} scores={mine ? scores : null} measured={measured} onPick={place} />
        {champions.length ? null : <p>{t('draft.noMatch')}</p>}
      </div>
    </m.section>
  );
}
