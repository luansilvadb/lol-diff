// One ban square: the banned champion, which jumps when the ban is made, or the empty place.
import { useRef } from 'react';
import { useBump } from '../../../shared/hooks/useBump.ts';
import { ChampIcon } from '../../database/index.ts';
import { PlusGlyph } from './PlusGlyph.tsx';

export function BanFace({ id, canFill }: { id: string | null; canFill: boolean }) {
  const ref = useRef<HTMLSpanElement>(null);
  useBump(ref, id, 1.4);
  return (
    <span ref={ref} className="draft-ban-face">
      {id ? <ChampIcon id={id} size="sm" banned /> : <span className="draft-ban-vacant">{canFill ? <PlusGlyph size={12} /> : null}</span>}
    </span>
  );
}
