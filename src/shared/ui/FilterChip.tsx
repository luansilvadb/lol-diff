// A choice that filters what is under it (role, class, queue): the chosen one has a ground, which
// slides between the choices of a group. A choice of where to be is a ViewChip.
import type { ReactNode } from 'react';
import { ActivePill } from './motion/ActivePill.tsx';

interface Props { group: string; active: boolean; onClick: () => void; label?: string; title?: string; children: ReactNode }

export function FilterChip({ group, active, onClick, label, title, children }: Props) {
  return (
    <button type="button" className="filter-chip" aria-pressed={active} aria-label={label} title={title} onClick={onClick}>
      {children}
      {active ? <ActivePill group={group} /> : null}
    </button>
  );
}
