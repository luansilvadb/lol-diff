// A choice in a row of the Library (mode, role, class, category): the chosen one is underlined.
import type { ReactNode } from 'react';

interface Props { active: boolean; onClick: () => void; label?: string; children: ReactNode }

export function FilterChip({ active, onClick, label, children }: Props) {
  return (
    <button type="button" className="lib-chip" aria-pressed={active} aria-label={label} onClick={onClick}>
      {children}
      {active ? <span className="hz" aria-hidden="true" /> : null}
    </button>
  );
}
