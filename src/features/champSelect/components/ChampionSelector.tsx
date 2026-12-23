// Chooses the champion of one slot of the draft set by hand, in place of the champion in focus.
// Enter takes the first champion listed, Escape closes.
import { useEffect, useState } from 'react';
import { ROLES, type Role } from '../../../core/data/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { useGameData } from '../../database/index.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import { firstFree, isMySlot, pickerList, takenChampions, valueAt } from '../picker.ts';
import type { DraftModel, Target } from '../types.ts';
import { LaneFilter } from './LaneFilter.tsx';
import { PickerGrid } from './PickerGrid.tsx';
import { SelectorHead } from './SelectorHead.tsx';

interface Props { model: DraftModel; target: Target; scores: Record<string, number>; onClose: () => void }

export function ChampionSelector({ model, target, scores, onClose }: Props) {
  const t = useT();
  const data = useGameData();
  const service = useService(ChampSelectService);
  const [text, setText] = useState('');
  const [role, setRole] = useState<Role | null>(target.kind === 'pick' ? ROLES[target.index] : null);
  const current = valueAt(model, target);
  const mine = isMySlot(model, target);
  const champions = pickerList([...data.champions], { text, role, scores: mine ? scores : null });
  const taken = takenChampions(model, current);
  const first = firstFree(champions, taken);
  const place = (id: string | null) => {
    if (target.kind === 'ban') service.setBan(target.side, target.index, id);
    else if (target.side === 'ally') service.setAlly(target.index, id);
    else service.setEnemy(target.index, id);
    onClose();
  };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      e.preventDefault();
      onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });
  return (
    <section className={cx('sup draft-picker', target.side)} aria-label={t('draft.chooseChampion')}>
      <SelectorHead target={target} mine={mine} filled={!!current} onClear={() => place(null)} onClose={onClose} />
      <input className="input" type="search" autoFocus aria-label={t('draft.search')} placeholder={t('draft.search')} value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => { if (e.key === 'Enter' && first) { e.preventDefault(); place(first.id); } }} />
      <LaneFilter value={text ? null : role} onChange={(r) => { setRole(r); setText(''); }} />
      <div className="draft-picker-list">
        <PickerGrid champions={champions} taken={taken} marked={[current, text ? first?.id ?? null : null]} scores={mine ? scores : null} onPick={place} />
        {champions.length ? null : <p>{t('draft.noMatch')}</p>}
      </div>
    </section>
  );
}
