// A choice of where to be among the few views of a screen: the chosen one has a line under it, which
// slides between the choices of a group. A choice that filters a list is a FilterChip.
import type { ReactNode } from 'react';
import { ActiveLine } from './motion/ActiveLine.tsx';

export function ViewChip({ group, active, onClick, children }: { group: string; active: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <button type="button" className="view-chip" aria-pressed={active} onClick={onClick}>
      {children}
      {active ? <ActiveLine group={group} /> : null}
    </button>
  );
}
