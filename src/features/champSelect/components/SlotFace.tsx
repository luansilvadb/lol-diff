// The portrait of a team slot, lit by what the slot is: it jumps when a champion takes the place.
import { useRef } from 'react';
import { useBump } from '../../../shared/hooks/useBump.ts';
import { cx } from '../../../shared/lib/format.ts';
import { useGameData } from '../../database/index.ts';
import type { SlotView } from '../slotView.ts';
import { PlusGlyph } from './PlusGlyph.tsx';

interface Props { id: string | null; ring: SlotView['ring']; canFill: boolean; faded: boolean }

export function SlotFace({ id, ring, canFill, faded }: Props) {
  const data = useGameData();
  const c = data.champ(id);
  const face = useRef<HTMLSpanElement>(null);
  useBump(face, id, 1.28);
  return (
    <span ref={face} className={cx('draft-face', `ring-${ring}`, !c && 'vacant', faded && 'faded')} aria-hidden="true">
      {c ? <img src={data.asset(c.icon)} alt="" /> : canFill ? <PlusGlyph size={16} /> : null}
    </span>
  );
}
