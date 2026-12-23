// A choice in a row of the Library (mode, role, class, category): the chosen one is underlined,
// and the line slides between the choices of a group.
import type { ReactNode } from 'react';
import { ActiveLine } from '../../../shared/ui/motion/ActiveLine.tsx';

interface Props { group: string; active: boolean; onClick: () => void; label?: string; children: ReactNode }

export function FilterChip({ group, active, onClick, label, children }: Props) {
  return (
    <button type="button" className="lib-chip" aria-pressed={active} aria-label={label} onClick={onClick}>
      {children}
      {active ? <ActiveLine group={group} /> : null}
    </button>
  );
}
