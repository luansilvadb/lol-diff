// The portrait of a team slot, lit by what the slot is: it jumps when a champion takes the place,
// and hovering it tells what the champion does.
import { useRef } from 'react';
import type { Brief } from '../../../core/recommendation/generatedTypes.ts';
import { useBump } from '../../../shared/hooks/useBump.ts';
import { cx } from '../../../shared/lib/format.ts';
import { useTooltip } from '../../../shared/ui/overlays/useTooltip.ts';
import { useGameData } from '../../database/index.ts';
import type { SlotView } from '../slotView.ts';
import { BriefLine } from './BriefLine.tsx';
import { PlusGlyph } from './PlusGlyph.tsx';

interface Props { id: string | null; ring: SlotView['ring']; canFill: boolean; faded: boolean; brief: Brief | null }

export function SlotFace({ id, ring, canFill, faded, brief }: Props) {
  const data = useGameData();
  const c = data.champ(id);
  const face = useRef<HTMLSpanElement>(null);
  useBump(face, id, 1.28);
  const tooltip = useTooltip(c && brief ? () => <div><h4>{c.name}</h4><BriefLine brief={brief} /></div> : null);
  return (
    <span ref={face} className={cx('draft-face', `ring-${ring}`, !c && 'vacant', faded && 'faded')} aria-hidden="true" {...tooltip}>
      {c ? <img src={data.asset(c.icon)} alt="" /> : canFill ? <PlusGlyph size={16} /> : null}
    </span>
  );
}
