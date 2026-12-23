// Horizontal bars in HTML; each bar's length is its value against the largest, the text (default:
// the value) after it.
import type { ReactNode } from 'react';
import { FillBar } from '../motion/FillBar.tsx';
import { COLORS } from './chartLayout.ts';

export interface BarRow { label: ReactNode; value: number; color?: string; text?: string; title?: string }

export function BarList({ rows }: { rows: BarRow[] }) {
  const top = Math.max(1, ...rows.map((r) => r.value));
  return (
    <div className="bar-list">
      {rows.map((r, i) => (
        <div className="bar-row" title={r.title} key={i}>
          <div className="bar-label">{r.label}</div>
          <div className="bar-track"><FillBar share={Math.max(0, Math.min(1, r.value / top))} style={{ background: r.color || COLORS.gold }} /></div>
          <div className="bar-value">{r.text ?? r.value}</div>
        </div>
      ))}
    </div>
  );
}
