// A plain box whose pieces come in one after the other, for the places that need nothing else
// than that (see useEntrance).
import { useRef, type ComponentPropsWithoutRef } from 'react';
import { useEntrance } from '../../hooks/useEntrance.ts';

interface Props extends ComponentPropsWithoutRef<'div'> {
  // Which pieces, inside the box.
  items: string;
  // Another value plays it again.
  replay?: unknown;
}

export function Entrance({ items, replay = null, ...box }: Props) {
  const ref = useRef<HTMLDivElement>(null);
  useEntrance(ref, replay, { items });
  return <div ref={ref} {...box} />;
}
