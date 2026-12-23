// A choice among a few, marked by the horizon line under it.
import type { ReactNode } from 'react';

export function TabChip({ on, onClick, children }: { on: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <button type="button" className="set-chip" aria-pressed={on} onClick={onClick}>
      {children}
      {on ? <span className="hz" aria-hidden="true" /> : null}
    </button>
  );
}
