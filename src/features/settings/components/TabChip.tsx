// A choice among a few, marked by the horizon line under it, which slides between the choices of a group.
import type { ReactNode } from 'react';
import { ActiveLine } from '../../../shared/ui/motion/ActiveLine.tsx';

export function TabChip({ group, on, onClick, children }: { group: string; on: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <button type="button" className="set-chip" aria-pressed={on} onClick={onClick}>
      {children}
      {on ? <ActiveLine group={group} /> : null}
    </button>
  );
}
