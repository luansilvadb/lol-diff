// One of the player's figures, large, with the lane opponent's under it.
import type { ReactNode } from 'react';
import { Waiting } from './Waiting.tsx';

interface Props { label: ReactNode; value: string | null; rival: string | null; waiting: boolean }

export function PostGameStat({ label, value, rival, waiting }: Props) {
  // A figure nobody is going to deliver leaves no empty label behind.
  if (value === null && !waiting) return null;
  return (
    <div>
      <dt>{label}</dt>
      <dd className="cap pg-figure">{value ?? (waiting ? <Waiting width={84} height={26} /> : null)}</dd>
      <dd className="pg-rival">{rival ?? (waiting ? <Waiting width={64} /> : null)}</dd>
    </div>
  );
}
